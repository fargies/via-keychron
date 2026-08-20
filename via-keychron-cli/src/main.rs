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

use std::io::stderr;

use anyhow::{Result, anyhow};
use clap::{ArgMatches, Command, arg, command};
use colored::Colorize;
use hidapi::HidApi;
use tracing_subscriber::{EnvFilter, Registry, fmt, layer::SubscriberExt, util::SubscriberInitExt};
use via_protocol_keychron::{KeyboardDevice, VKFeatures, ViaKeychronProtocol, discover_keyboards};

mod command;
mod misc;
mod rgb;

mod utils;
use utils::DisplayAsDebug;

pub fn find_keyboard(hid: &HidApi, device: Option<&String>) -> Result<KeyboardDevice> {
    let keyboards = discover_keyboards(hid);
    match device {
        Some(device) => keyboards
            .into_iter()
            .find(|f| {
                f.serial_number == device.as_str()
                    || f.product == device.as_str()
                    || (device.contains(':')
                        && &format!("{:04x}:{:04x}", f.vendor_id, f.product_id) == device)
            })
            .ok_or_else(|| anyhow::anyhow!("keyboard not found: {device}")),
        None => {
            if keyboards.len() == 1 {
                Ok(keyboards.into_iter().next().unwrap())
            } else {
                Err(anyhow::anyhow!("no keyboard found"))
            }
        }
    }
    .and_then(|info| KeyboardDevice::open(hid, info).map_err(anyhow::Error::from))
}

fn list_devices(hid: &HidApi, _: &ArgMatches) -> Result<()> {
    let keyboards = discover_keyboards(hid);
    if keyboards.is_empty() {
        eprintln!("{}", "No keyboard connected !".bold());
    } else {
        eprintln!("{}", "Keyboard(s) detected:".bold());
        keyboards.into_iter().for_each(|device| {
            println!(
                "  {} ({:04x}:{:04x}) {}",
                device.product, device.vendor_id, device.product_id, device.serial_number
            )
        });
    }
    Ok(())
}

macro_rules! print_list {
    ( $( ( $name:literal, $value:expr ) ), + ) => {
        {
            let mut indent = 0;
            print_list!(indent, $( ( $name, $value ) ), *)
        }
    };
    ( $indent:ident, $( ( $name:literal, $value:expr ) ), + ) => {
        {
            use colored::Colorize;
            $( $indent = $name.len().max($indent); ) *
            $( println!("{}: {:3$}{}", $name.bold(), "", $value, $indent - $name.len()); ) *
        }
    }
}
pub(crate) use print_list;

use crate::command::CommandTrait;

pub fn check_feature(proto: &ViaKeychronProtocol, feature: VKFeatures) -> Result<()> {
    if !proto.get_support_features()?.contains(feature) {
        Err(anyhow!("Feature not supported on this device"))
    } else {
        Ok(())
    }
}

fn show_info(hid: &HidApi, args: &ArgMatches) -> Result<()> {
    let kbd = find_keyboard(hid, args.get_one("device"))?;
    let device = &kbd.info;
    let proto = ViaKeychronProtocol::new(&kbd);
    let info = proto.load_info()?;

    println!("{}", "Device Info".blue().bold().underline());
    print_list!(
        ("Product", device.product),
        ("Serial Number", device.serial_number),
        (
            "USB ID",
            format!("{:04x}:{:04x}", device.product_id, device.vendor_id)
        ),
        (
            "Firmware Version",
            match info.firmware_version.as_ref() {
                Some(v) => v.as_str(),
                None => "?",
            }
        ),
        ("Features", yaml_serde::to_string(&info.features)?.trim())
    );
    if let Some(proto) = info.protocol.as_ref() {
        print_list!(
            ("Protocol", DisplayAsDebug::Borrowed(&proto.protocol)),
            ("Protocol Version", proto.version)
        );
    }
    if let Some(misc) = info.misc.as_ref() {
        println!("\n{}", "Misc Extension".blue().bold().underline());
        print_list!(
            ("Misc Version", misc.protocol_version),
            (
                "Misc Features",
                yaml_serde::to_string(&misc.features)?.trim()
            )
        );
    }
    if let Some(rgb) = info.rgb.as_ref() {
        println!("\n{}", "KEYCHRON_RGB Extension".blue().bold().underline());
        print_list!(
            (
                "RGB Version",
                format!(
                    "{}.{}",
                    rgb.protocol_version.major, rgb.protocol_version.minor
                )
            ),
            ("RGB Led Count", rgb.led_count),
            ("RGB Regions Count", rgb.mixed.get_region_count()),
            ("RGB Effects/Regions", rgb.mixed.get_effects_per_region())
        );
    }
    if let Some(analog) = info.analog.as_ref() {
        println!("\n{}", "ANALOG_MATRIX Extension".blue().bold().underline());
        print_list!(
            ("Analog Protocol Version", analog.protocol_version.version),
            (
                "Analog Matrix",
                format!(
                    "{}x{}",
                    analog.profile_info.get_col_count(),
                    analog.profile_info.get_row_count()
                )
            ),
            ("Analog Keys", analog.profile_info.get_key_count()),
            (
                "Analog Profile Count",
                analog.profile_info.get_profile_count()
            ),
            (
                "Analog Profile Index",
                analog.profile_info.get_current_profile()
            ),
            ("Analog SOCD Count", analog.profile_info.get_socd_count()),
            ("Analog OKMC Count", analog.profile_info.get_okmc_count()),
            (
                "Analog Profile Size",
                analog.profile_info.get_raw_profile_byte_size()
            )
        );
    }

    Ok(())
}

fn main() {
    Registry::default()
        .with(EnvFilter::from_default_env())
        .with(fmt::layer().with_writer(stderr))
        .init();

    let matches = command!()
        .subcommand_required(true)
        .infer_subcommands(true)
        .infer_long_args(true)
        .subcommand(
            Command::new("list")
                .aliases(["list-devices"])
                .about("List connected devices"),
        )
        .subcommand(
            Command::new("info")
                .about("Retrieve detailed information from device")
                .arg(arg!(-d --device <DEVICE> "keyboard device")),
        )
        .defer(|cmd| {
            let cmd = misc::MISC.register(cmd);
            rgb::RGB.register(cmd)
        })
        .get_matches();

    let hid = HidApi::new().expect("failed to open hidapi");
    let ret = matches
        .subcommand()
        .map_or(Ok(()), |(cmd, args)| match cmd {
            "list" => list_devices(&hid, args),
            "info" => show_info(&hid, args),
            cmd if misc::MISC.dispatch(&hid, cmd, args)? => Ok(()),
            cmd if rgb::RGB.dispatch(&hid, cmd, args)? => Ok(()),
            _ => Err(anyhow!("unknown subcommand {cmd}")),
        });
    if let Err(err) = ret {
        eprintln!("{}", err.to_string().red());
        std::process::exit(1);
    }
}
