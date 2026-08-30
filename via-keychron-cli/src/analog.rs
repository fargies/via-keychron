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

use clap::Args;
use hidapi::HidApi;
use via_protocol_keychron::{VKFeatures, ViaKeychronProtocol};

use crate::{check_feature, find_keyboard};

mod info;
mod key_config;

/// Analog related operations
#[derive(Args)]
pub struct Analog {
    /// Keyboard device
    #[arg(global = true, long = "device", short = 'd')]
    device: Option<String>,

    #[command(subcommand)]
    command: AnalogCommand,
}

#[derive(clap::Subcommand)]
enum AnalogCommand {
    Info(info::Info),
    KeyConfig(key_config::KeyConfig),
    Okmc,
    Profile,
    Socd,
    Save,
}

impl Analog {
    pub fn execute(&self, hid: &HidApi) -> anyhow::Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::ANALOG_MATRIX)?;

        match &self.command {
            AnalogCommand::Info(d) => d.execute(&proto),
            AnalogCommand::KeyConfig(d) => d.execute(&proto),
            AnalogCommand::Okmc => todo!(),
            AnalogCommand::Profile => todo!(),
            AnalogCommand::Socd => todo!(),
            AnalogCommand::Save => todo!(),
        }
    }
}
