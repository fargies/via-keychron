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

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use hidapi::HidApi;
use via_protocol_keychron::VKHsv;

mod indicators;
mod info;
mod layout;
mod mixed;
mod per_key;

#[derive(Subcommand)]
enum RgbCommand {
    Info(info::Info),
    Indicators(indicators::Indicators),
    MixedMode(mixed::MixedMode),
    Layout(layout::Layout),
    PerKey(per_key::PerKey),
}

/// RGB related operations
#[derive(Args)]
pub struct Rgb {
    /// Keyboard device
    #[arg(global = true, long = "device", short = 'd')]
    device: Option<String>,

    #[command(subcommand)]
    command: RgbCommand,
}

impl Rgb {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        match &self.command {
            RgbCommand::Info(d) => d.execute(hid),
            RgbCommand::Indicators(d) => d.execute(hid),
            RgbCommand::MixedMode(d) => d.execute(hid),
            RgbCommand::Layout(d) => d.execute(hid),
            RgbCommand::PerKey(d) => d.execute(hid),
        }
    }
}

pub fn parse_color(value: &str) -> Result<VKHsv> {
    let color =
        csscolorparser::parse(value).with_context(|| format!("Failed to parse color: {value}"))?;
    Ok(VKHsv::from(color))
}
