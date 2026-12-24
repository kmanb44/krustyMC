#[allow(clippy::wildcard_imports)]
use super::*;
use crate::net::java::packet_error;
use pumpkin_util::version::JavaMinecraftVersion;
use tracing::warn;

impl PendingConnection {
    /// Checks the client's decrypted verify token against the one sent with the request.
    async fn verify_encryption_token(
        &mut self,
        server: &Server,
        token: &[u8],
    ) -> Result<(), EncryptionError> {
        let Some(expected) = self.verify_token.take() else {
            return Err(EncryptionError::NoPendingVerifyToken);
        };

        let decrypted = server.decrypt(token).await?;
        if decrypted.as_slice() == expected.as_slice() {
            Ok(())
        } else {
            Err(EncryptionError::VerifyTokenMismatch)
        }
    }

    async fn accept_shared_secret(
        &mut self,
        server: &Server,
        shared_secret: &[u8],
        verify_token: &[u8],
    ) -> Result<(StreamKeys, String), EncryptionError> {
        self.verify_encryption_token(server, verify_token).await?;
        let secret: [u8; 16] = server
            .decrypt(shared_secret)
            .await?
            .try_into()
            .map_err(|_| EncryptionError::SharedWrongLength)?;
        Ok((
            StreamKeys::from_shared_secret(secret),
            server.digest_secret(&secret),
        ))
    }

    fn accept_key_exchange(
        &mut self,
        client_key: &[u8],
        signature: &[u8],
        client_name: &str,
    ) -> Result<(StreamKeys, String), EncryptionError> {
        let exchange = self
            .session_key_exchange
            .take()
            .ok_or(EncryptionError::NoPendingKeyExchange)?;
        let keys = exchange.create_session_keys(client_key, client_name)?;
        if let Err(error) = keys.verify_integrity(signature) {
            warn!("Signature mismatch, potential tampering detected!");
            return Err(error);
        }
        Ok((
            keys.stream_keys(signature),
            keys.keys_authentication_digest()?,
        ))
    }

    pub async fn handle_encryption_response(
        &mut self,
        server: &Arc<Server>,
        encryption_response: SEncryptionResponse,
    ) -> Option<PacketHandlerResult> {
        debug!("Handling encryption");
        let profile_name = {
            let Some(profile) = self.gameprofile.as_ref() else {
                debug!("No `GameProfile`");
                self.kick(packet_error()).await;
                return Some(PacketHandlerResult::Stop);
            };
            profile.name.clone()
        };

        let accepted = match &encryption_response {
            SEncryptionResponse::Rsa {
                shared_secret,
                verify_token,
            } => {
                self.accept_shared_secret(server, shared_secret, verify_token)
                    .await
            }
            SEncryptionResponse::KeyExchange {
                client_key,
                signature,
            } => self.accept_key_exchange(client_key, signature, &profile_name),
        };
        let (stream_keys, server_hash) = match accepted {
            Ok(accepted) => accepted,
            Err(error) => {
                debug!(
                    "Rejecting encryption response from '{}': {error}",
                    self.address
                );
                let reason = match error {
                    EncryptionError::NoPendingVerifyToken
                    | EncryptionError::VerifyTokenMismatch => {
                        "Failed to verify encryption token".to_owned()
                    }
                    EncryptionError::FailedDecrypt => "Failed to decrypt shared secret".to_owned(),
                    error => error.to_string(),
                };
                debug!("{reason}");
                self.kick(packet_error()).await;
                return Some(PacketHandlerResult::Stop);
            }
        };

        let confirms_options = self.version.load() >= JavaMinecraftVersion::V_26_4;
        if !confirms_options && let Err(error) = self.set_encryption(&stream_keys).await {
            debug!("Failed to enable encryption: {error}");
            self.kick(packet_error()).await;
            return Some(PacketHandlerResult::Stop);
        }

        if server.advanced_config.networking.java.online_mode {
            match self.authenticate(server, &server_hash, &profile_name).await {
                Ok(new_profile) => self.gameprofile = Some(new_profile),
                Err(error) => {
                    self.kick(match error {
                        AuthError::FailedResponse => TextComponent::translate_cross(
                            translation::java::MULTIPLAYER_DISCONNECT_AUTHSERVERS_DOWN,
                            translation::bedrock::DISCONNECT_LOGINFAILEDINFO_SERVERSUNAVAILABLE,
                            [],
                        ),
                        AuthError::UnverifiedUsername => TextComponent::translate_cross(
                            translation::java::MULTIPLAYER_DISCONNECT_UNVERIFIED_USERNAME,
                            translation::bedrock::DISCONNECT_LOGINFAILEDINFO_INVALIDSESSION,
                            [],
                        ),
                        AuthError::Banned => TextComponent::translate_cross(
                            translation::java::DISCONNECT_LOGINFAILEDINFO_USERBANNED,
                            translation::java::DISCONNECT_LOGINFAILEDINFO_USERBANNED,
                            [],
                        ),
                        AuthError::DisallowedAction => TextComponent::translate_cross(
                            translation::java::DISCONNECT_LOGINFAILEDINFO_INSUFFICIENTPRIVILEGES,
                            translation::java::DISCONNECT_LOGINFAILEDINFO_INSUFFICIENTPRIVILEGES,
                            [],
                        ),
                        e => TextComponent::translate_cross(
                            translation::java::DISCONNECT_LOGINFAILEDINFO,
                            translation::bedrock::DISCONNECT_LOGINFAILEDINFO,
                            [TextComponent::text(e.to_string())],
                        ),
                    })
                    .await;
                    return Some(PacketHandlerResult::Stop);
                }
            }
        }

        if !confirms_options {
            return self.finish_encrypted_login(server).await;
        }
        self.pending_stream_keys = Some(stream_keys);
        self.send_packet_now(&CApplyOptions::new(FLAG_ENCRYPTION))
            .await;
        None
    }

    pub async fn handle_options_applied(
        &mut self,
        server: &Arc<Server>,
    ) -> Option<PacketHandlerResult> {
        let Some(stream_keys) = self.pending_stream_keys.take() else {
            debug!("Unexpected acknowledgement packet");
            self.kick(packet_error()).await;
            return Some(PacketHandlerResult::Stop);
        };
        if let Err(error) = self.set_encryption(&stream_keys).await {
            debug!("Failed to enable encryption: {error}");
            self.kick(packet_error()).await;
            return Some(PacketHandlerResult::Stop);
        }
        self.finish_encrypted_login(server).await
    }

    async fn finish_encrypted_login(
        &mut self,
        server: &Arc<Server>,
    ) -> Option<PacketHandlerResult> {
        let Some(profile) = self.gameprofile.clone() else {
            return Some(PacketHandlerResult::Stop);
        };

        // Vanilla kicks the old session and lets the new login in, so a player whose old
        // connection hasn't timed out yet can reconnect instead of being refused.
        let online = server
            .get_player_by_uuid(profile.id)
            .or_else(|| server.get_player_by_name(&profile.name));
        if let Some(online_player) = online {
            debug!(
                "Player (IP '{}', username '{}', UUID '{}') logged in while '{}' ('{}') was online; kicking the old session",
                &self.address,
                &profile.name,
                &profile.id,
                &online_player.gameprofile.name,
                &online_player.gameprofile.id
            );
            online_player.kick(
                crate::net::DisconnectReason::LoggedInOtherLocation,
                &TextComponent::translate_cross(
                    translation::java::MULTIPLAYER_DISCONNECT_DUPLICATE_LOGIN,
                    translation::bedrock::DISCONNECTIONSCREEN_LOGGEDINOTHERLOCATION,
                    [],
                ),
            );
            drop(online_player);
            let mut waited = 0;
            while (server.get_player_by_uuid(profile.id).is_some()
                || server.get_player_by_name(&profile.name).is_some())
                && waited < 100
            {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                waited += 1;
            }
            if waited == 100 {
                self.kick(TextComponent::translate_cross(
                    translation::java::MULTIPLAYER_DISCONNECT_DUPLICATE_LOGIN,
                    translation::bedrock::DISCONNECTIONSCREEN_LOGGEDINOTHERLOCATION,
                    [],
                ))
                .await;
                return Some(PacketHandlerResult::Stop);
            }
        }

        self.finish_login(server, &profile).await
    }

    /// Fires the pre login event and sends the login success packet.
    pub(super) async fn finish_login(
        &mut self,
        server: &Arc<Server>,
        profile: &GameProfile,
    ) -> Option<PacketHandlerResult> {
        let mut pre_login_event =
            crate::plugin::api::events::player::async_player_pre_login::AsyncPlayerPreLoginEvent {
                player_name: profile.name.clone(),
                player_uuid: profile.id,
                ip_address: self.address,
                kick_message: TextComponent::translate_cross(
                    translation::java::MULTIPLAYER_DISCONNECT_GENERIC,
                    translation::java::MULTIPLAYER_DISCONNECT_GENERIC,
                    [],
                ),
                cancelled: false,
            };
        pre_login_event = server.plugin_manager.fire(server, pre_login_event).await;
        if pre_login_event.cancelled {
            self.kick(pre_login_event.kick_message).await;
            return Some(PacketHandlerResult::Stop);
        }

        let version = self.version.load();
        let mut options = 0;
        if let Some(compression) = self.requested_compression.take()
            && version >= JavaMinecraftVersion::V_1_8
        {
            self.send_packet_now(&CSetCompression::new(
                pumpkin_protocol::codec::var_int::VarInt(compression.threshold as i32),
            ))
            .await;
            if version >= JavaMinecraftVersion::V_26_4 {
                options |= FLAG_COMPRESSION;
                self.requested_compression = Some(compression);
            } else {
                self.set_compression(&compression);
            }
        }

        let props = profile.properties.load();
        let packet = CLoginSuccess::new(
            &profile.id,
            &profile.name,
            &props,
            false,
            uuid::Uuid::new_v4(),
            options,
        );
        self.send_packet_now(&packet).await;
        self.login_success_sent = true;
        // Clients before 1.20.2 have no configuration state and enter play right away.
        if self.version.load() < JavaMinecraftVersion::V_1_20_2 {
            self.connection_state.store(ConnectionState::Play);
            if let Some(reason) = crate::net::can_not_join(profile, &self.address, server).await {
                self.kick(reason).await;
                return Some(PacketHandlerResult::Stop);
            }
            return Some(PacketHandlerResult::ReadyToPlay(
                profile.clone(),
                self.config.clone().unwrap_or_default(),
            ));
        }
        None
    }

    /// Verifies the client with the session server and validates its profile.
    async fn authenticate(
        &self,
        server: &Server,
        hash: &str,
        username: &str,
    ) -> Result<GameProfile, AuthError> {
        let ip = self.address.ip();
        let mut profile = authentication::authenticate(
            username,
            hash,
            &ip,
            &server.advanced_config.networking.java.authentication,
        )
        .await?;

        if let Some(actions) = &profile.profile_actions {
            if server
                .advanced_config
                .networking
                .java
                .authentication
                .player_profile
                .allow_banned_players
            {
                for allowed in &server
                    .advanced_config
                    .networking
                    .java
                    .authentication
                    .player_profile
                    .allowed_actions
                {
                    if !actions.contains(allowed) {
                        return Err(AuthError::DisallowedAction);
                    }
                }
                if !actions.is_empty() {
                    return Err(AuthError::Banned);
                }
            } else if !actions.is_empty() {
                return Err(AuthError::Banned);
            }
        }
        authentication::retain_valid_textures(
            &mut profile,
            &server
                .advanced_config
                .networking
                .java
                .authentication
                .textures,
        );
        Ok(profile)
    }
}
