// Thunder Aces: /buildid shows which binaries the server is really running.
use crate::command::argument_builder::{ArgumentBuilder, command};
use crate::command::context::command_context::CommandContext;
use crate::command::node::dispatcher::CommandDispatcher;
use crate::command::node::{CommandExecutor, CommandExecutorResult};
use pumpkin_util::PermissionLvl;
use pumpkin_util::permission::{Permission, PermissionDefault, PermissionRegistry};
use pumpkin_util::text::TextComponent;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::io::Read;
use std::sync::OnceLock;

const DESCRIPTION: &str =
    "Shows the SHA-256 of the running pumpkin binary and PatchBukkit library.";
const PERMISSION: &str = "minecraft:command.buildid";

fn sha256_file(path: &str) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let mut hex = String::with_capacity(64);
    let digest = hasher.finalize();
    for byte in digest.iter() {
        let _ = write!(hex, "{byte:02x}");
    }
    Some(hex)
}

/// The binary this process was started from, even if the file was replaced on disk since.
fn running_binary() -> &'static str {
    static HASH: OnceLock<String> = OnceLock::new();
    HASH.get_or_init(|| sha256_file("/proc/self/exe").unwrap_or_else(|| "unavailable".into()))
}

/// The PatchBukkit library mapped into this process, if loaded.
fn patchbukkit_library() -> String {
    static HASH: OnceLock<String> = OnceLock::new();
    HASH.get_or_init(|| {
        let Ok(maps) = std::fs::read_to_string("/proc/self/maps") else {
            return "unavailable".into();
        };
        let Some(line) = maps.lines().find(|l| l.contains("libpatchbukkit")) else {
            return "not loaded".into();
        };
        let Some(path) = line.split_once('/').map(|(_, p)| format!("/{p}")) else {
            return "unavailable".into();
        };
        let replaced = path.ends_with(" (deleted)");
        let path = path.trim_end_matches(" (deleted)");
        let hash = sha256_file(path).unwrap_or_else(|| "unavailable".into());
        if replaced {
            format!("{hash} (file on disk was replaced after start)")
        } else {
            hash
        }
    })
    .clone()
}

struct BuildIdExecutor;

impl CommandExecutor for BuildIdExecutor {
    fn execute(&self, context: &CommandContext) -> CommandExecutorResult {
        let lines = [
            format!("pumpkin {}", env!("CARGO_PKG_VERSION")),
            format!("pumpkin sha256: {}", running_binary()),
            format!("libpatchbukkit.so sha256: {}", patchbukkit_library()),
        ];
        for line in lines {
            context
                .source
                .send_feedback(TextComponent::text(line), false);
        }
        Ok(1)
    }
}

pub fn register(dispatcher: &mut CommandDispatcher, registry: &PermissionRegistry) {
    registry.register_permission_or_panic(Permission::new(
        PERMISSION,
        DESCRIPTION,
        PermissionDefault::Op(PermissionLvl::Two),
    ));

    dispatcher.register(
        command("buildid", DESCRIPTION)
            .requires(PERMISSION)
            .executes(BuildIdExecutor),
    );
}
