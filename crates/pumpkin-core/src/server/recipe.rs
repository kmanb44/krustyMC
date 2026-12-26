use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, RwLock};

use pumpkin_data::item::Item;
use pumpkin_data::recipes::{
    CookingRecipe, CookingRecipeKind, CookingRecipeType, RecipeIngredientTypes, RecipeResultStruct,
    get_cooking_recipe_with_ingredient, get_recipe_experience,
};
use pumpkin_protocol::codec::recipe::{
    OwnedCookingRecipe, OwnedCookingRecipeType, OwnedRecipeIngredient,
};

use pumpkin_inventory::crafting::recipe_provider::RecipeProvider;
pub use pumpkin_protocol::codec::recipe::DynamicRecipe;

/// Cooking recipes besides the built-in ones, and the built-in ones that are gone.
#[derive(Default)]
struct Cooking {
    added: Vec<&'static CookingRecipeType>,
    removed: HashSet<String>,
    /// shortcut: recipes are kept forever as furnaces take `'static` ones; each different recipe only once.
    known: HashMap<String, &'static CookingRecipeType>,
}

static COOKING: LazyLock<RwLock<Cooking>> = LazyLock::new(RwLock::default);

fn keep(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn cooking_from(recipe: &OwnedCookingRecipeType) -> CookingRecipeType {
    let build = |recipe: &OwnedCookingRecipe| CookingRecipe {
        recipe_id: keep(&recipe.recipe_id),
        category: recipe.category.clone(),
        group: recipe.group.as_deref().map(keep),
        ingredient: match &recipe.ingredient {
            OwnedRecipeIngredient::Simple(id) => RecipeIngredientTypes::Simple(keep(id)),
            OwnedRecipeIngredient::Tagged(tag) => RecipeIngredientTypes::Tagged(keep(tag)),
            OwnedRecipeIngredient::OneOf(ids) => RecipeIngredientTypes::OneOf(Box::leak(
                ids.iter().map(|id| keep(id)).collect::<Box<[_]>>(),
            )),
        },
        cookingtime: recipe.cooking_time,
        experience: recipe.experience,
        result: RecipeResultStruct {
            id: keep(&recipe.result.item_id),
            count: recipe.result.count,
            components: &[],
        },
    };
    match recipe {
        OwnedCookingRecipeType::Blasting(recipe) => CookingRecipeType::Blasting(build(recipe)),
        OwnedCookingRecipeType::Smelting(recipe) => CookingRecipeType::Smelting(build(recipe)),
        OwnedCookingRecipeType::Smoking(recipe) => CookingRecipeType::Smoking(build(recipe)),
        OwnedCookingRecipeType::CampfireCooking(recipe) => {
            CookingRecipeType::CampfireCooking(build(recipe))
        }
    }
}

const fn cooking_as<'a>(
    recipe: &'a CookingRecipeType,
    kind: &CookingRecipeKind,
) -> Option<&'a CookingRecipe> {
    match (recipe, kind) {
        (CookingRecipeType::Blasting(recipe), CookingRecipeKind::Blasting)
        | (CookingRecipeType::Smelting(recipe), CookingRecipeKind::Smelting)
        | (CookingRecipeType::Smoking(recipe), CookingRecipeKind::Smoking)
        | (CookingRecipeType::CampfireCooking(recipe), CookingRecipeKind::CampfireCooking) => {
            Some(recipe)
        }
        _ => None,
    }
}

/// What `item` cooks into: added recipes first, then the built-in ones nobody removed.
#[must_use]
pub fn cooking_recipe(item: &Item, kind: CookingRecipeKind) -> Option<&'static CookingRecipe> {
    let cooking = COOKING
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    cooking
        .added
        .iter()
        .filter_map(|recipe| cooking_as(recipe, &kind))
        .find(|recipe| recipe.ingredient.match_item(item))
        .or_else(|| {
            get_cooking_recipe_with_ingredient(item, kind)
                .filter(|recipe| !cooking.removed.contains(recipe.recipe_id))
        })
}

#[must_use]
pub fn cooking_experience(recipe_id: &str) -> Option<f32> {
    let cooking = COOKING
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    cooking
        .known
        .values()
        .map(|recipe| match recipe {
            CookingRecipeType::Blasting(recipe)
            | CookingRecipeType::Smelting(recipe)
            | CookingRecipeType::Smoking(recipe)
            | CookingRecipeType::CampfireCooking(recipe) => recipe,
        })
        .find(|recipe| recipe.recipe_id == recipe_id)
        .map(|recipe| recipe.experience)
        .or_else(|| get_recipe_experience(recipe_id))
}

/// Takes a built-in cooking recipe out of use, or puts it back.
pub fn set_cooking_removed(recipe_id: &str, removed: bool) {
    let mut cooking = COOKING
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if removed {
        cooking.removed.insert(recipe_id.to_string());
    } else {
        cooking.removed.remove(recipe_id);
    }
}

#[must_use]
pub fn is_cooking_removed(recipe_id: &str) -> bool {
    COOKING
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .removed
        .contains(recipe_id)
}

fn show_cooking(recipes: &[DynamicRecipe]) {
    let mut cooking = COOKING
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let added = recipes
        .iter()
        .filter_map(|recipe| match recipe {
            DynamicRecipe::Cooking(recipe) => Some(recipe),
            _ => None,
        })
        .map(|recipe| {
            *cooking
                .known
                .entry(format!("{recipe:?}"))
                .or_insert_with(|| Box::leak(Box::new(cooking_from(recipe))))
        })
        .collect();
    cooking.added = added;
}

pub struct RecipeManager {
    dynamic_recipes: RwLock<Vec<DynamicRecipe>>,
}

impl Default for RecipeManager {
    fn default() -> Self {
        Self::new()
    }
}

impl RecipeManager {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            dynamic_recipes: RwLock::new(Vec::new()),
        }
    }

    pub fn add_recipe(&self, recipe: DynamicRecipe) {
        let mut recipes = self
            .dynamic_recipes
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        recipes.push(recipe);
        show_cooking(&recipes);
    }

    pub fn add_recipes(&self, new_recipes: impl IntoIterator<Item = DynamicRecipe>) {
        let mut recipes = self
            .dynamic_recipes
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        recipes.extend(new_recipes);
        show_cooking(&recipes);
    }

    pub fn set_recipes(&self, new_recipes: Vec<DynamicRecipe>) {
        let mut recipes = self
            .dynamic_recipes
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *recipes = new_recipes;
        show_cooking(&recipes);
    }

    pub fn clear(&self) {
        let mut recipes = self
            .dynamic_recipes
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        recipes.clear();
        show_cooking(&recipes);
    }

    pub fn get_dynamic_recipes_internal(&self) -> Vec<DynamicRecipe> {
        self.dynamic_recipes
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl RecipeProvider for RecipeManager {
    fn get_dynamic_recipes(&self) -> Vec<DynamicRecipe> {
        self.dynamic_recipes
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn added_cooking_recipes_win_and_removed_ones_are_gone() {
        let manager = RecipeManager::new();
        assert!(cooking_recipe(&Item::BEDROCK, CookingRecipeKind::Smelting).is_none());
        manager.add_recipe(
            crate::data::datapack::recipe_loader::parse_recipe(
                "plugin",
                "bedrock",
                r#"{"type":"minecraft:smelting","ingredient":"minecraft:bedrock","result":{"id":"minecraft:diamond","count":3},"experience":2.5,"cookingtime":40}"#,
            )
            .unwrap(),
        );
        let recipe = cooking_recipe(&Item::BEDROCK, CookingRecipeKind::Smelting).unwrap();
        assert_eq!((recipe.cookingtime, recipe.result.count), (40, 3));
        assert_eq!(cooking_experience("plugin:bedrock"), Some(2.5));
        assert!(cooking_recipe(&Item::BEDROCK, CookingRecipeKind::Smoking).is_none());

        let vanilla = cooking_recipe(&Item::RAW_IRON, CookingRecipeKind::Smelting).unwrap();
        set_cooking_removed(vanilla.recipe_id, true);
        assert!(cooking_recipe(&Item::RAW_IRON, CookingRecipeKind::Smelting).is_none());
        set_cooking_removed(vanilla.recipe_id, false);
        assert!(cooking_recipe(&Item::RAW_IRON, CookingRecipeKind::Smelting).is_some());
    }
}
