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
use clap::Args;
use colored::Colorize;
use hidapi::HidApi;
use via_protocol_keychron::ViaKeychronProtocol;

use crate::{find_keyboard, print_list, utils::DisplayAsDebug};

/// Retrieve detailed information from the device
#[derive(Args)]
pub struct Info {
    /// Keyboard device
    #[arg(global = true, long = "device", short = 'd')]
    device: Option<String>,
}

impl Info {
    pub fn show_info(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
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
                ("RGB Mixed Regions Count", rgb.mixed.get_region_count()),
                (
                    "RGB Mixed Effects/Regions",
                    rgb.mixed.get_effects_per_region()
                )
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
                ("Analog Keys Count", analog.profile_info.get_key_count()),
                (
                    "Analog Profiles Count",
                    analog.profile_info.get_profile_count()
                ),
                (
                    "Analog Current Profile Index",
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
}
