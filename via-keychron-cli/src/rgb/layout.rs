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
use via_protocol_keychron::{VKRgbTrait, ViaKeychronProtocol};

use crate::utils::TabledLayout;

/// Display the keyboard led layout
#[derive(Args)]
pub struct Layout {}

impl Layout {
    pub fn execute(&self, proto: &ViaKeychronProtocol) -> Result<()> {
        let rgb_layout = proto.get_rgb_layout()?;
        println!("{}", "RGB Led Layout".blue().bold().underline());
        let mut builder = tabled::builder::Builder::with_capacity(
            rgb_layout.get_row_count(),
            rgb_layout.get_col_count(),
        );

        for row in rgb_layout.matrix.iter() {
            builder.push_record(row.iter().map(|col| {
                format!(
                    "{:^3}",
                    match col {
                        Some(idx) => idx.to_string().blue(),
                        None => "---".blue().dimmed(),
                    }
                )
            }));
        }

        println!("{}", builder.build_layout());
        Ok(())
    }
}
