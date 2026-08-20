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

use std::sync::LazyLock;

use anyhow::Result;
use clap::{ArgMatches, Command};
use colored::Colorize;
use hidapi::HidApi;
use via_protocol_keychron::{VKFeatures, VKRgbTrait, ViaKeychronProtocol};

use crate::{
    check_feature,
    command::{BoxedCommandTrait, CommandRegistry, CommandTrait},
    find_keyboard, print_list,
};

mod layout;

static REGISTRY: LazyLock<CommandRegistry> = LazyLock::new(|| {
    CommandRegistry::from([
        MixedInfo::boxed(),
        layout::MixedLayout::boxed(),
        MixedEffect::boxed(),
    ])
});

#[derive(Default)]
pub(super) struct Mixed {}

impl CommandTrait for Mixed {
    fn name(&self) -> &'static str {
        "mixed"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .about("Mixed RGB mode")
            .subcommand_required(true)
            .defer(|cmd| REGISTRY.register(cmd))
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        if let Some((cmd, args)) = args.subcommand() {
            return REGISTRY.dispatch(hid, cmd, args).and(Ok(()));
        }
        Ok(())
    }
}

#[derive(Default)]
struct MixedInfo {}

impl CommandTrait for MixedInfo {
    fn name(&self) -> &'static str {
        "info"
    }

    fn command(&self) -> Command {
        Command::new(self.name()).about("Mixed mode information")
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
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

#[derive(Default)]
struct MixedEffect {}

impl CommandTrait for MixedEffect {
    fn name(&self) -> &'static str {
        "effect"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .visible_alias("effect-list")
            .about("Effect list information")
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;

        let info = proto.get_mixed_info()?;
        for region in 0..info.get_region_count() {
            println!(
                "{}",
                format!("RGB Mixed Region {}:", region).bold().underline()
            );
            // print_list!(
            //     ("Regions", info.get_region_count()),
            //     ("Effects per Region", info.get_effects_per_region())
            // );
        }
        Ok(())
    }
}
