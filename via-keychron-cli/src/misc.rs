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

use anyhow::{Result, anyhow};
use clap::{Arg, ArgAction, ArgMatches, Command, arg, value_parser};
use colored::Colorize;
use hidapi::HidApi;
use via_protocol_keychron::{
    VKDebounceType, VKLanguageLayout, VKMiscFeatures, VKMiscTrait, VKSnapClickType,
    ViaKeychronProtocol,
};

use crate::{
    command::{BoxedCommandTrait, CommandRegistry, CommandTrait},
    find_keyboard, print_list,
    utils::DisplayIter,
};

static REGISTRY: LazyLock<CommandRegistry> = LazyLock::new(|| {
    CommandRegistry::from([
        Debounce::boxed(),
        DfuInfo::boxed(),
        Language::boxed(),
        Nkro::boxed(),
        ReportRate::boxed(),
        SnapClick::boxed(),
        WirelessLpm::boxed(),
    ])
});

pub fn check_feature(proto: &ViaKeychronProtocol, feature: VKMiscFeatures) -> Result<()> {
    if !proto.get_misc_info()?.features.contains(feature) {
        Err(anyhow!("Feature not supported on this device"))
    } else {
        Ok(())
    }
}

pub(super) const MISC: Misc = Misc {};
pub(super) struct Misc {}

impl CommandTrait for Misc {
    fn name(&self) -> &'static str {
        "misc"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .about("Misc related operations")
            .subcommand_required(true)
            .arg(arg!(-d --device <DEVICE> "keyboard device").global(true))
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
struct Debounce {}

impl CommandTrait for Debounce {
    fn name(&self) -> &'static str {
        "debounce"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .about("Debounce related configuration")
            .defer(|cmd| {
                cmd.args([
                    Arg::new("type")
                        .long("type")
                        .required(false)
                        .help("debounce type to set")
                        .long_help(format!(
                            "debounce type to set: {}",
                            DisplayIter::new(VKDebounceType::iter().map(|v| {
                                yaml_serde::to_string(&v)
                                    .unwrap_or_else(|_| "?".into())
                                    .trim()
                                    .to_string()
                            }))
                        )),
                    Arg::new("time")
                        .long("time")
                        .required(false)
                        .help("debounce delay to set")
                        .long_help("debounce delay to set: [0-255]"),
                ])
            })
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::DEBOUNCE)?;

        let mut debounce = proto.get_debounce()?;
        let mut send = false;

        if let Some(arg) = args.get_one::<String>("type") {
            debounce.set_type(yaml_serde::from_str(arg.as_str())?);
            send = true;
        }

        if let Some(arg) = args.get_one::<String>("time") {
            debounce.set_time(yaml_serde::from_str(arg.as_str())?);
            send = true;
        }

        let debounce = if send {
            debounce.send(&proto)?;
            proto.get_debounce()?
        } else {
            debounce
        };
        println!("{}", "Debounce Info".blue().bold().underline());
        print_list!(
            ("Type", yaml_serde::to_string(&debounce.get_type())?.trim()),
            ("Time", &debounce.get_time())
        );

        Ok(())
    }
}

#[derive(Default)]
struct DfuInfo {}

impl CommandTrait for DfuInfo {
    fn name(&self) -> &'static str {
        "dfu-info"
    }

    fn command(&self) -> Command {
        Command::new(self.name()).about("Low-level micro-controller information")
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::DFU_INFO)?;

        let info = proto.get_dfu_info()?;
        println!("{}", "DFU Info".blue().bold().underline());
        print_list!(
            ("name", &info.name),
            ("chip", &yaml_serde::to_string(&info.chip)?.trim())
        );
        Ok(())
    }
}

#[derive(Default)]
struct Language {}

impl CommandTrait for Language {
    fn name(&self) -> &'static str {
        "language"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .about("Language layout configuration")
            .defer(|cmd| {
                cmd.args([Arg::new("language")
                    .long("language")
                    .visible_alias("lang")
                    .required(false)
                    .help("language to set")
                    .long_help(format!(
                        "language type to set: {}",
                        DisplayIter::new(VKLanguageLayout::iter().map(|v| {
                            yaml_serde::to_string(&v)
                                .unwrap_or_else(|_| "?".into())
                                .trim()
                                .to_string()
                        }))
                    ))])
            })
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::LANGUAGE)?;

        if let Some(arg) = args.get_one::<String>("language") {
            proto.set_language(&yaml_serde::from_str(arg.as_str())?)?;
        }
        let value = proto.get_language()?;
        print_list!(("Language", yaml_serde::to_string(&value)?.trim()));
        Ok(())
    }
}

#[derive(Default)]
struct Nkro {}

impl CommandTrait for Nkro {
    fn name(&self) -> &'static str {
        "nkro"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .about("N-Key Rollover (NKRO) configuration")
            .defer(|cmd| {
                cmd.args([
                    Arg::new("enable")
                        .long("enable")
                        .visible_alias("enabled")
                        .num_args(0..=1)
                        .default_missing_value("true")
                        .value_parser(value_parser!(bool))
                        .help("enable NKRO feature"),
                    Arg::new("disable")
                        .long("disable")
                        .action(ArgAction::SetTrue)
                        .help("disable NKRO feature")
                        .conflicts_with("enable"),
                ])
            })
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::NKRO)?;

        if let Some(arg) =
            args.get_one::<bool>("enable")
                .copied()
                .or_else(|| match args.get_flag("disable") {
                    true => Some(false),
                    false => None,
                })
        {
            let mut nkro = proto.get_nkro()?;
            if !nkro.is_available() {
                return Err(anyhow!(
                    "Failed to set NKRO, feature not available on this device"
                ));
            }
            nkro.set_enabled(arg);
            proto.set_nkro(&nkro)?;
        }
        let nkro = proto.get_nkro()?;
        println!("{}", "N-Key Rollover (NKRO) Info".blue().bold().underline());
        print_list!(
            ("Enabled", nkro.is_enabled()),
            ("Available", nkro.is_available()),
            ("Adaptive", nkro.is_adaptive())
        );
        Ok(())
    }
}

#[derive(Default)]
struct ReportRate {}

impl CommandTrait for ReportRate {
    fn name(&self) -> &'static str {
        "report-rate"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .about("Report-rate configuration")
            .defer(|cmd| {
                cmd.args([Arg::new("div")
                    .long("div")
                    .required(false)
                    .help("divider to to set")])
            })
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::REPORT_RATE)?;

        if let Some(arg) = args.get_one::<String>("div") {
            let mut value = proto.get_report_rate()?;

            value.set_div(yaml_serde::from_str(arg.as_str())?);
            proto.set_report_rate(&value)?;
        }
        let value = proto.get_report_rate()?;
        println!("{}", "Report-rate Info".blue().bold().underline());
        print_list!(("Div", value.get_div()));
        Ok(())
    }
}

#[derive(Default)]
struct SnapClick {}

impl CommandTrait for SnapClick {
    fn name(&self) -> &'static str {
        "snap-click"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .about("Snap-click configuration")
            .defer(|cmd| {
                cmd.subcommand(Command::new("list").about("list all snap-clicks (default)"))
                    .subcommand(
                        Command::new("add").about("add a snap-click").args([
                            Arg::new("type")
                                .required(true)
                                .help("snap-click type to set")
                                .long_help(format!(
                                    "snap-click type to set: {}",
                                    DisplayIter::new(VKSnapClickType::iter().map(|v| {
                                        yaml_serde::to_string(&v)
                                            .unwrap_or_else(|_| "?".into())
                                            .trim()
                                            .to_string()
                                    }))
                                )),
                            Arg::new("keycode")
                                .required(true)
                                .value_parser(value_parser!(u8))
                                .num_args(2)
                                .help("keycodes to set"),
                        ]),
                    )
                    .subcommand(
                        Command::new("remove")
                            .about("remove a snap-click")
                            .args([Arg::new("index")
                                .value_parser(value_parser!(usize))
                                .required(true)
                                .help("snap-click index to remove")]),
                    )
            })
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);

        check_feature(&proto, VKMiscFeatures::SNAP_CLICK)?;

        match args.subcommand() {
            Some(("add", args)) => {
                let keys: Vec<u8> = args.get_many("keycode").unwrap().copied().collect();
                let snap_type: VKSnapClickType =
                    yaml_serde::from_str(args.get_one::<String>("type").unwrap().as_str())?;
                let mut value = proto.get_snap_click()?;
                match value
                    .config
                    .iter_mut()
                    .find(|v| v.snap_type == VKSnapClickType::None)
                {
                    Some(cfg) => {
                        cfg.snap_type = snap_type;
                        cfg.keycode = [keys[0], keys[1]];
                    }
                    None => return Err(anyhow!("Failed to add, no slots free")),
                }
                proto.set_snap_click(&value)?;
            }
            Some(("remove", args)) => {
                let index: usize = *args.get_one("index").unwrap();
                let mut value = proto.get_snap_click()?;
                match value.config.get_mut(index) {
                    Some(cfg) => {
                        cfg.snap_type = VKSnapClickType::None;
                        cfg.keycode.fill(0);
                    }
                    None => return Err(anyhow!("Failed to remove, index out of bounds")),
                }
                proto.set_snap_click(&value)?;
            }
            _ => {
                let value = proto.get_snap_click()?;
                println!("{}", "Snap-click Info".blue().bold().underline());
                for (num, value) in value.config.into_iter().enumerate() {
                    println!(
                        "{}: type: {} keycodes: [{}, {}]",
                        num.to_string().bold(),
                        yaml_serde::to_string(&value.snap_type)?.trim(),
                        yaml_serde::to_string(&value.keycode[0])?.trim(),
                        yaml_serde::to_string(&value.keycode[1])?.trim()
                    )
                }
            }
        }

        Ok(())
    }
}

#[derive(Default)]
struct WirelessLpm {}

impl CommandTrait for WirelessLpm {
    fn name(&self) -> &'static str {
        "wireless-lpm"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .visible_alias("lpm")
            .about("Wireless LPM configuration")
            .defer(|cmd| {
                cmd.args([
                    Arg::new("backlit")
                        .long("backlit-disable-time")
                        .visible_aliases(["backlit", "backlit-time", "backlit-idle-time"])
                        .help("set backlit disable time")
                        .value_parser(value_parser!(u16)),
                    Arg::new("connected")
                        .long("connected-idle-time")
                        .visible_aliases(["connected", "idle-time", "idle"])
                        .help("set connected idle time")
                        .value_parser(value_parser!(u16)),
                ])
            })
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::WIRELESS_LPM)?;

        let mut lpm = proto.get_wireless_lpm()?;
        let mut send = false;

        if let Some(&value) = args.get_one::<u16>("backlit") {
            lpm.set_backlit_disable_time(value);
            send = true;
        }
        if let Some(&value) = args.get_one::<u16>("connected") {
            lpm.set_connected_idle_time(value);
            send = true;
        }

        let lpm = if send {
            lpm.send(&proto)?;
            proto.get_wireless_lpm()?
        } else {
            lpm
        };
        println!("{}", "Wireless LPM Info".blue().bold().underline());
        print_list!(
            (
                "Backlit Disable Time [seconds]",
                lpm.get_backlit_disable_time()
            ),
            (
                "Connected Idle Time [seconds]",
                lpm.get_connected_idle_time()
            )
        );
        Ok(())
    }
}
