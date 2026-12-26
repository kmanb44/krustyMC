use super::recipe_book_add::{
    resolve_item_tag, write_dynamic_ingredient_holderset, write_dynamic_result_slot_display,
    write_ingredient_holderset, write_result_slot_display,
};
use crate::codec::recipe::{DynamicRecipe, OwnedCookingRecipeType, OwnedRecipeIngredient};
use crate::{
    ClientPacket, ServerPacket,
    ser::{NetworkReadSliceExt, NetworkWriteExt, ReadingError, WritingError},
};
use pumpkin_data::item::Item;
use pumpkin_data::packet::clientbound::play::UPDATE_RECIPES;
use pumpkin_data::potion_brewing::BREWING_RECIPES;
use pumpkin_data::recipes::{
    CookingRecipeType, RECIPES_COOKING, RECIPES_SMITHING_TRANSFORM, RECIPES_SMITHING_TRIM,
    RECIPES_STONECUTTING, RecipeIngredientTypes,
};
use pumpkin_macros::java_packet;
use pumpkin_util::version::JavaMinecraftVersion;
use std::collections::BTreeSet;

#[java_packet(UPDATE_RECIPES)]
pub struct CUpdateRecipes<'a> {
    pub raw_data: &'a [u8],
}

impl<'a> CUpdateRecipes<'a> {
    #[must_use]
    pub const fn new(raw_data: &'a [u8]) -> Self {
        Self { raw_data }
    }
}

impl ClientPacket for CUpdateRecipes<'_> {
    fn write_packet_data(
        &self,
        mut write: impl std::io::Write,
        _version: &JavaMinecraftVersion,
    ) -> Result<(), WritingError> {
        write.write_slice(self.raw_data)?;
        Ok(())
    }
}

impl<'a> ServerPacket<'a> for CUpdateRecipes<'a> {
    fn read(bytebuf: &mut &'a [u8], _version: &JavaMinecraftVersion) -> Result<Self, ReadingError> {
        let raw_data = bytebuf.read_remaining_slice_borrowed(usize::MAX)?;
        Ok(Self { raw_data })
    }
}

/// The items a kind of slot takes, by the name of vanilla's `RecipePropertySet`.
#[derive(Default)]
struct PropertySet(BTreeSet<u16>);

impl PropertySet {
    fn add(&mut self, id: &str) {
        let key = id.strip_prefix("minecraft:").unwrap_or(id);
        self.0
            .extend(Item::from_registry_key(key).map(|item| item.id));
    }

    fn add_tag(&mut self, tag: &str, version: JavaMinecraftVersion) {
        let items = resolve_item_tag(tag, version).unwrap_or_default();
        self.0.extend(items.iter().map(|item| item.id));
    }

    fn ingredient(&mut self, ingredient: &RecipeIngredientTypes, version: JavaMinecraftVersion) {
        match ingredient {
            RecipeIngredientTypes::Simple(id) => self.add(id),
            RecipeIngredientTypes::Tagged(tag) => self.add_tag(tag, version),
            RecipeIngredientTypes::OneOf(ids) => ids.iter().for_each(|id| self.add(id)),
        }
    }

    fn owned(&mut self, ingredient: &OwnedRecipeIngredient, version: JavaMinecraftVersion) {
        match ingredient {
            OwnedRecipeIngredient::Simple(id) => self.add(id),
            OwnedRecipeIngredient::Tagged(tag) => self.add_tag(tag, version),
            OwnedRecipeIngredient::OneOf(ids) => ids.iter().for_each(|id| self.add(id)),
        }
    }
}

/// The body of [`CUpdateRecipes`]. Without it clients show no stonecutter recipes and refuse to put anything
/// into the slots of a smithing table.
pub fn recipe_data(
    dynamic: &[DynamicRecipe],
    is_removed: &dyn Fn(&str) -> bool,
    version: JavaMinecraftVersion,
) -> Result<Vec<u8>, WritingError> {
    let mut template = PropertySet::default();
    let mut base = PropertySet::default();
    let mut addition = PropertySet::default();
    let mut furnace = PropertySet::default();
    let mut blast_furnace = PropertySet::default();
    let mut smoker = PropertySet::default();
    let mut campfire = PropertySet::default();
    let mut brewing_input = PropertySet::default();
    let mut brewing_reagent = PropertySet::default();

    for recipe in RECIPES_SMITHING_TRANSFORM {
        template.ingredient(&recipe.template, version);
        base.ingredient(&recipe.base, version);
        addition.ingredient(&recipe.addition, version);
    }
    for recipe in RECIPES_SMITHING_TRIM {
        template.ingredient(&recipe.template, version);
        base.ingredient(&recipe.base, version);
        addition.ingredient(&recipe.addition, version);
    }
    for recipe in RECIPES_COOKING {
        let (set, recipe) = match recipe {
            CookingRecipeType::Smelting(recipe) => (&mut furnace, recipe),
            CookingRecipeType::Blasting(recipe) => (&mut blast_furnace, recipe),
            CookingRecipeType::Smoking(recipe) => (&mut smoker, recipe),
            CookingRecipeType::CampfireCooking(recipe) => (&mut campfire, recipe),
        };
        if !is_removed(recipe.recipe_id) {
            set.ingredient(&recipe.ingredient, version);
        }
    }
    for recipe in BREWING_RECIPES {
        brewing_input.0.insert(recipe.from_item().id);
        brewing_reagent.0.insert(recipe.ingredient().id);
    }

    let mut cutting = Vec::new();
    for recipe in dynamic {
        match recipe {
            DynamicRecipe::SmithingTransform(recipe) => {
                template.owned(&recipe.template, version);
                base.owned(&recipe.base, version);
                addition.owned(&recipe.addition, version);
            }
            DynamicRecipe::SmithingTrim(recipe) => {
                template.owned(&recipe.template, version);
                base.owned(&recipe.base, version);
                addition.owned(&recipe.addition, version);
            }
            DynamicRecipe::Cooking(recipe) => {
                let (set, recipe) = match recipe {
                    OwnedCookingRecipeType::Smelting(recipe) => (&mut furnace, recipe),
                    OwnedCookingRecipeType::Blasting(recipe) => (&mut blast_furnace, recipe),
                    OwnedCookingRecipeType::Smoking(recipe) => (&mut smoker, recipe),
                    OwnedCookingRecipeType::CampfireCooking(recipe) => (&mut campfire, recipe),
                };
                set.owned(&recipe.ingredient, version);
            }
            DynamicRecipe::Brewing(recipe) => {
                brewing_input.add(&recipe.input_item);
                brewing_reagent.add(&recipe.reagent);
            }
            DynamicRecipe::Stonecutting(recipe) => cutting.push(recipe),
            DynamicRecipe::Crafting(_) | DynamicRecipe::SpecialCrafting(_) => {}
        }
    }

    let sets = [
        ("smithing_template", template),
        ("smithing_base", base),
        ("smithing_addition", addition),
        ("furnace_input", furnace),
        ("blast_furnace_input", blast_furnace),
        ("smoker_input", smoker),
        ("campfire_input", campfire),
        ("brewing_input", brewing_input),
        ("brewing_reagent", brewing_reagent),
    ];
    let mut data = Vec::new();
    data.write_var_int(&(sets.len() as i32).into())?;
    for (name, PropertySet(items)) in sets {
        data.write_string(&format!("minecraft:{name}"))?;
        data.write_var_int(&(items.len() as i32).into())?;
        for id in items {
            data.write_var_int(&i32::from(id).into())?;
        }
    }

    // In the order of the stonecutter's own list: the client answers with a position in it.
    data.write_var_int(&((RECIPES_STONECUTTING.len() + cutting.len()) as i32).into())?;
    for recipe in RECIPES_STONECUTTING {
        write_ingredient_holderset(&mut data, &recipe.ingredient, version)?;
        write_result_slot_display(&mut data, &recipe.result, version)?;
    }
    for recipe in cutting {
        write_dynamic_ingredient_holderset(&mut data, &recipe.ingredient, version)?;
        write_dynamic_result_slot_display(&mut data, &recipe.result, version)?;
    }
    Ok(data)
}
