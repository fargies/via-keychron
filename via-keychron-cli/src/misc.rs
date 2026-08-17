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

use anyhow::{Result, anyhow};
use clap::{Arg, ArgMatches, Command, arg, value_parser};
use colored::Colorize;
use hidapi::HidApi;
use via_protocol_keychron::{
    VKDebounceType, VKLanguageLayout, VKMiscFeatures, VKMiscTrait, VKSnapClickType,
    ViaKeychronProtocol,
};

use crate::{command::CommandTrait, find_keyboard, print_list, utils::DisplayIter};

pub fn register(command: Command) -> Command {
    command
        .subcommand(Debounce::command())
        .subcommand(DfuInfo::command())
        .subcommand(Language::command())
        .subcommand(Nkro::command())
        .subcommand(ReportRate::command())
        .subcommand(SnapClick::command())
        .subcommand(WirelessLpm::command())
}

pub fn execute(hid: &HidApi, cmd: &str, args: &ArgMatches) -> Result<bool> {
    match cmd {
        Debounce::CMD => Debounce::execute(hid, args)?,
        DfuInfo::CMD => DfuInfo::execute(hid, args)?,
        Language::CMD => Language::execute(hid, args)?,
        Nkro::CMD => Nkro::execute(hid, args)?,
        ReportRate::CMD => ReportRate::execute(hid, args)?,
        SnapClick::CMD => SnapClick::execute(hid, args)?,
        WirelessLpm::CMD => WirelessLpm::execute(hid, args)?,
        _ => return Ok(false),
    }
    Ok(true)
}

pub fn check_feature(proto: &ViaKeychronProtocol, feature: VKMiscFeatures) -> Result<()> {
    if !proto.get_misc_info()?.features.contains(feature) {
        Err(anyhow!("Feature not supported on this device"))
    } else {
        Ok(())
    }
}

struct Debounce {}

impl CommandTrait for Debounce {
    const CMD: &str = "debounce";

    fn command() -> Command {
        Command::new(Self::CMD)
            .about("Debounce related configuration")
            .defer(|cmd| {
                cmd.args([
                    arg!(-d --device <DEVICE> "keyboard device"),
                    Arg::new("type")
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
                        .required(false)
                        .help("debounce delay to set")
                        .long_help("debounce delay to set: [0-255]"),
                ])
            })
    }

    fn execute(hid: &HidApi, args: &ArgMatches) -> Result<()> {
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

struct DfuInfo {}

impl CommandTrait for DfuInfo {
    const CMD: &str = "dfu-info";

    fn command() -> Command {
        Command::new(Self::CMD)
            .about("Low-level micro-controller information")
            .arg(arg!(-d --device <DEVICE> "keyboard device"))
    }

    fn execute(hid: &HidApi, args: &ArgMatches) -> Result<()> {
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

struct Language {}

impl CommandTrait for Language {
    const CMD: &str = "language";

    fn command() -> Command {
        Command::new(Self::CMD)
            .about("Language layout configuration")
            .defer(|cmd| {
                cmd.args([
                    arg!(-d --device <DEVICE> "keyboard device"),
                    Arg::new("language")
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
                        )),
                ])
            })
    }

    fn execute(hid: &HidApi, args: &ArgMatches) -> Result<()> {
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

struct Nkro {}

impl CommandTrait for Nkro {
    const CMD: &str = "nkro";

    fn command() -> Command {
        Command::new(Self::CMD)
            .about("N-Key Rollover (NKRO) configuration")
            .defer(|cmd| {
                cmd.args([
                    arg!(-d --device <DEVICE> "keyboard device"),
                    Arg::new("enabled")
                        .required(false)
                        .help("nkro state to set"),
                ])
            })
    }

    fn execute(hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::NKRO)?;

        if let Some(arg) = args.get_one::<String>("enabled") {
            let mut nkro = proto.get_nkro()?;
            if !nkro.is_available() {
                return Err(anyhow!(
                    "Failed to set NKRO, feature not available on this device"
                ));
            }
            nkro.set_enabled(yaml_serde::from_str(arg.as_str())?);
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

struct ReportRate {}

impl CommandTrait for ReportRate {
    const CMD: &str = "report-rate";

    fn command() -> Command {
        Command::new(Self::CMD)
            .about("Report-rate configuration")
            .defer(|cmd| {
                cmd.args([
                    arg!(-d --device <DEVICE> "keyboard device"),
                    Arg::new("div").required(false).help("divider to to set"),
                ])
            })
    }

    fn execute(hid: &HidApi, args: &ArgMatches) -> Result<()> {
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

struct SnapClick {}

impl CommandTrait for SnapClick {
    const CMD: &str = "snap-click";

    fn command() -> Command {
        Command::new(Self::CMD)
            .about("Snap-click configuration")
            .defer(|cmd| {
                cmd.infer_subcommands(true)
                    .arg(arg!(-d --device <DEVICE> "keyboard device"))
                    .subcommand(Command::new("list").about("list all snap-clicks (default)"))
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

    fn execute(hid: &HidApi, args: &ArgMatches) -> Result<()> {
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

struct WirelessLpm {}

impl CommandTrait for WirelessLpm {
    const CMD: &str = "wireless-lpm";

    fn command() -> Command {
        Command::new(Self::CMD)
            .visible_alias("lpm")
            .arg(arg!(-d --device <DEVICE> "keyboard device"))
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

    fn execute(hid: &HidApi, args: &ArgMatches) -> Result<()> {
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
            ("Backlit Disable Time [seconds]", lpm.get_backlit_disable_time()),
            ("Connected Idle Time [seconds]", lpm.get_connected_idle_time())
        );
        Ok(())
    }
}
