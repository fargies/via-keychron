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
use clap::{ArgMatches, Command};
use colored::Colorize;
use hidapi::HidApi;
use via_protocol_keychron::{VKFeatures, VKRgbTrait, ViaKeychronProtocol};

use crate::{check_feature, command::CommandTrait, find_keyboard};

#[derive(Default)]
pub(super) struct Layout {}

impl CommandTrait for Layout {
    fn name(&self) -> &'static str {
        "layout"
    }

    fn command(&self) -> Command {
        Command::new("layout").about("Display the keyboard led layout")
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;

        let rgb_layout = proto.get_rgb_layout()?;
        println!("{}", "RGB Led Layout".blue().bold().underline());
        for row in rgb_layout.matrix.iter() {
            for col in row.iter() {
                match col {
                    Some(idx) => print!("{:^3} ", idx.to_string().blue()),
                    None => print!("{}  ", "--".blue().dimmed()),
                }
            }
            println!();
        }
        Ok(())
    }
}
