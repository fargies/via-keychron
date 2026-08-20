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

use anyhow::{Context, Result};
use clap::{Arg, ArgAction, ArgMatches, Command, arg, value_parser};
use colored::Colorize;
use hidapi::HidApi;
use via_protocol_keychron::{VKFeatures, VKHsv, VKRgbTrait, ViaKeychronProtocol};

use crate::{
    check_feature,
    command::{BoxedCommandTrait, CommandRegistry, CommandTrait},
    find_keyboard, print_list,
};

mod layout;
mod mixed;

static REGISTRY: LazyLock<CommandRegistry> = LazyLock::new(|| {
    CommandRegistry::from([
        Indicators::boxed(),
        mixed::Mixed::boxed(),
        layout::Layout::boxed(),
    ])
});

pub(super) const RGB: Rgb = Rgb {};
pub(super) struct Rgb {}

impl CommandTrait for Rgb {
    fn name(&self) -> &'static str {
        "rgb"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .about("RGB related operations")
            .subcommand_required(true)
            .args([arg!(-d --device <DEVICE> "keyboard device").global(true)])
            .defer(|cmd| REGISTRY.register(cmd))
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        if let Some((cmd, args)) = args.subcommand() {
            REGISTRY.dispatch(hid, cmd, args)?;
        }
        Ok(())
    }
}

#[derive(Default)]
struct Indicators {}

impl CommandTrait for Indicators {
    fn name(&self) -> &'static str {
        "indicators"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .about("Indicators leds configuration")
            .defer(|cmd| {
                cmd.args([
                    Arg::new("enable")
                        .long("enable")
                        .visible_alias("enabled")
                        .help("enable/disable indicators")
                        .num_args(0..=1)
                        .default_missing_value("true")
                        .value_parser(value_parser!(bool)),
                    Arg::new("disable")
                        .long("disable")
                        .action(ArgAction::SetTrue)
                        .help("disable indicators")
                        .conflicts_with("enable"),
                    Arg::new("color")
                        .long("color")
                        .help("color to set (css-color, ex: #ff00ff or blue)")
                        .required(false),
                ])
            })
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;

        let mut value = proto.get_indicators()?;
        let mut send = false;

        if let Some(arg) =
            args.get_one::<bool>("enable")
                .copied()
                .or_else(|| match args.get_flag("disable") {
                    true => Some(false),
                    false => None,
                })
        {
            value.set_enabled(arg);
            send = true;
        }
        if let Some(color) = args.get_one::<String>("color") {
            value.set_color(&VKHsv::from(
                csscolorparser::parse(color.as_str())
                    .with_context(|| format!("Failed to parse color: {color}"))?,
            ));
            send = true;
        }

        let value = if send {
            proto.set_indicators(&value)?;
            proto.get_indicators()?
        } else {
            value
        };

        println!("{}", "Indicators Info".blue().bold().underline());
        print_list!(
            (
                "Indicators",
                yaml_serde::to_string(&value.get_indicators())
                    .unwrap()
                    .trim()
            ),
            ("Enabled", value.is_enabled()),
            ("Color", csscolorparser::Color::from(value.get_color()))
        );
        Ok(())
    }
}
