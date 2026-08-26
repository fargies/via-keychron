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
use via_protocol_keychron::{VKFeatures, VKHsv, VKRgbTrait, ViaKeychronProtocol};

use crate::{check_feature, find_keyboard, print_list, rgb::parse_color};

/// Indicators leds configuration
#[derive(Args)]
pub struct Indicators {
    /// Enable/disable indicators
    #[arg(long = "enable", visible_alias = "enabled")]
    #[arg(default_missing_value = "true", num_args = 0..=1)]
    enable: Option<bool>,

    /// Disable indicators
    #[arg(long = "disable", conflicts_with = "enable")]
    disable: bool,

    /// Color to set (css-color, ex: #ff00ff or "blue")
    #[arg(long = "color")]
    #[arg(value_parser = parse_color)]
    color: Option<VKHsv>,

    #[arg(from_global)]
    device: Option<String>,
}

impl Indicators {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;

        let mut value = proto.get_indicators()?;
        let mut send = false;

        if let Some(arg) = self.enable.or(match self.disable {
            true => Some(false),
            false => None,
        }) {
            value.set_enabled(arg);
            send = true;
        }
        if let Some(ref color) = self.color {
            value.set_color(color);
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
