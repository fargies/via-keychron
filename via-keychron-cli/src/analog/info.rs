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
use via_protocol_keychron::{VKAnalogTrait, ViaKeychronProtocol};

use crate::print_list;

/// Keychron Analog extension information
#[derive(Args)]
pub struct Info {}

impl Info {
    pub fn execute(&self, proto: &ViaKeychronProtocol) -> Result<()> {
        let analog = proto.get_analog_info()?;

        println!("{}", "Keychron Analog Info".blue().bold().underline());
        print_list!(
            ("Version", analog.protocol_version.version),
            (
                "Matrix",
                format!(
                    "{}x{}",
                    analog.profile_info.get_col_count(),
                    analog.profile_info.get_row_count()
                )
            ),
            ("Keys Count", analog.profile_info.get_key_count()),
            ("Profiles Count", analog.profile_info.get_profile_count()),
            (
                "Current Profile Index",
                analog.profile_info.get_current_profile()
            ),
            ("SOCD Count", analog.profile_info.get_socd_count()),
            ("OKMC Count", analog.profile_info.get_okmc_count()),
            (
                "Profile Size",
                analog.profile_info.get_raw_profile_byte_size()
            )
        );
        Ok(())
    }
}
