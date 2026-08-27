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
use via_protocol_keychron::{VKFeatures, VKRgbTrait, ViaKeychronProtocol};

use crate::{check_feature, find_keyboard, print_list};

/// Keychron RGB extension information
#[derive(Args)]
pub struct Info {
    #[arg(from_global)]
    device: Option<String>,
}

impl Info {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;
        let rgb = proto.get_rgb_info()?;

        println!("{}", "Keychron RGB Info".blue().bold().underline());
        print_list!(
            (
                "Version",
                format!(
                    "{}.{}",
                    rgb.protocol_version.major, rgb.protocol_version.minor
                )
            ),
            ("Led Count", rgb.led_count),
            ("Mixed Regions Count", rgb.mixed.get_region_count()),
            ("Mixed Effects/Regions", rgb.mixed.get_effects_per_region())
        );
        Ok(())
    }
}
