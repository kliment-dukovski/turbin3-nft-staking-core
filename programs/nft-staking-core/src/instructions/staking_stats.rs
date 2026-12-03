use anchor_lang::prelude::*;
use mpl_core::{
    accounts::BaseCollectionV1,
    fetch_plugin,
    instructions::UpdateCollectionPluginV1CpiBuilder,
    types::{Attributes, Plugin, PluginType},
};

use crate::errors::StakingError;

pub fn update_total_staked<'info>(
    collection: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    update_authority: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    mpl_core_program: &AccountInfo<'info>,
    signer_seeds: &[&[u8]],
    increment: bool,
) -> Result<()> {

    // Fetch collection-level attributes
    let (_, attributes, _) =
        fetch_plugin::<BaseCollectionV1, Attributes>(
            collection,
            PluginType::Attributes,
        )?;

    let mut attribute_list = attributes.attribute_list;

    // Find the total_staked counter
    let counter = attribute_list
        .iter_mut()
        .find(|attribute| attribute.key == "total_staked")
        .ok_or(StakingError::InvalidStakingCounter)?;

    // Convert the stored string into a number
    let current_total = counter
        .value
        .parse::<u64>()
        .map_err(|_| StakingError::InvalidStakingCounter)?;

    // Increment or decrement the counter
    let new_total = if increment {
        current_total
            .checked_add(1)
            .ok_or(StakingError::Overflow)?
    } else {
        current_total
            .checked_sub(1)
            .ok_or(StakingError::Overflow)?
    };

    counter.value = new_total.to_string();

    // Update the collection's Attributes plugin
    UpdateCollectionPluginV1CpiBuilder::new(mpl_core_program)
        .collection(collection)
        .payer(payer)
        .authority(Some(update_authority))
        .system_program(system_program)
        .plugin(Plugin::Attributes(Attributes {
            attribute_list,
        }))
        .invoke_signed(&[signer_seeds])?;

    Ok(())
}