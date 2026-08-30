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
use clap::{Parser, Subcommand};
use colored::Colorize;
use hidapi::HidApi;
use tracing_subscriber::{EnvFilter, Registry, fmt, layer::SubscriberExt, util::SubscriberInitExt};
use via_protocol_keychron::{KeyboardDevice, VKFeatures, ViaKeychronProtocol, discover_keyboards};

mod analog;
mod info;
mod misc;
mod rgb;

mod utils;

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

pub fn check_feature(proto: &ViaKeychronProtocol, feature: VKFeatures) -> Result<()> {
    if !proto.get_support_features()?.contains(feature) {
        Err(anyhow!("Feature not supported on this device"))
    } else {
        Ok(())
    }
}

/// Via-Keychron command-line utility
#[derive(Parser)]
#[command(version, about, infer_long_args = true, infer_subcommands = true)]
struct VKCli {
    #[command(subcommand)]
    command: VKCliCommand,
}

#[derive(Subcommand)]
enum VKCliCommand {
    /// List connected devices
    #[command(alias = "list-devices")]
    List,

    Info(info::Info),
    Misc(misc::Misc),
    Rgb(rgb::Rgb),
    Analog(analog::Analog),
}

impl VKCli {
    pub fn list_devices(&self, hid: &HidApi) -> Result<()> {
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
}

fn main() {
    Registry::default()
        .with(EnvFilter::from_default_env())
        .with(fmt::layer().with_writer(stderr))
        .init();

    let vkcli = VKCli::parse();

    let hid = HidApi::new().expect("failed to open hidapi");
    let ret = match vkcli.command {
        VKCliCommand::List => vkcli.list_devices(&hid),
        VKCliCommand::Info(info) => info.show_info(&hid),
        VKCliCommand::Misc(misc) => misc.execute(&hid),
        VKCliCommand::Rgb(rgb) => rgb.execute(&hid),
        VKCliCommand::Analog(analog) => analog.execute(&hid),
    };

    if let Err(err) = ret {
        eprintln!("{}", err.to_string().red());
        std::process::exit(1);
    }
}
