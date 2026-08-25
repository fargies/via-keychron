/*
** Copyright (C) 2025 Sylvain Fargier
**
** This software is provided 'as-is', without any express or implied
** warranty.  In no event will the authors be held liable for any damages
** arising from the use of this software.
**
** Permission is granted to anyone to use this software for any purpose,
** including commercial applications, and to alter it and redistribute it
** freely, subject to the following restrictions:
**
** 1. The origin of this software must not be misrepresented; you must not
**    claim that you wrote the original software. If you use this software
**    in a product, an acknowledgment in the product documentation would be
**    appreciated but is not required.
** 2. Altered source versions must be plainly marked as such, and must not be
**    misrepresented as being the original software.
** 3. This notice may not be removed or altered from any source distribution.
**
** Author: Sylvain Fargier <fargier.sylvain@gmail.com>
*/

use anyhow::Result;
use clap::{Args, Subcommand};
use colored::Colorize;
use hidapi::HidApi;
use via_protocol_keychron::{VKFeatures, VKRgbTrait, ViaKeychronProtocol};

use crate::{check_feature, find_keyboard, print_list};

mod effect;
mod layout;

#[derive(Subcommand)]
enum MixedModeCommand {
    Info(MixedInfo),
    Layout(layout::MixedLayout),
    Effect(effect::MixedEffect),
}

/// Mixed RGB mode
#[derive(Args)]
pub struct MixedMode {
    #[command(subcommand)]
    command: MixedModeCommand,
}

impl MixedMode {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        match &self.command {
            MixedModeCommand::Info(info) => info.execute(hid),
            MixedModeCommand::Layout(layout) => layout.execute(hid),
            MixedModeCommand::Effect(effect) => effect.execute(hid),
        }
    }
}

/// Mixed mode information
#[derive(Args)]
struct MixedInfo {
    #[arg(from_global)]
    device: Option<String>,
}

impl MixedInfo {
    fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;

        let info = proto.get_mixed_info()?;
        println!("{}", "RGB Mixed Mode Info".blue().bold().underline());
        print_list!(
            ("Regions", info.get_region_count()),
            ("Effects per Region", info.get_effects_per_region())
        );
        Ok(())
    }
}
