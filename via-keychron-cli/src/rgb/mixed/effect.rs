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

use std::io::Write;

use anyhow::{Result, anyhow};
use clap::{Arg, ArgMatches, Command, value_parser};
use colored::Colorize;
use hidapi::HidApi;
use via_protocol_keychron::{VKFeatures, VKHsv, VKRgbTrait, ViaKeychronProtocol};

use crate::{check_feature, command::CommandTrait, find_keyboard, print_list, utils::RangeGeneric};

type RegionEffectArg = (u8, RangeGeneric<u8>);

fn parse_region_effect_arg(value: &str) -> Result<RegionEffectArg, anyhow::Error> {
    match value.split_once(':') {
        Some((region, effect)) => Ok((
            region.parse::<u8>()?,
            yaml_serde::from_str::<RangeGeneric<u8>>(effect)
                .or_else(|_| effect.parse::<u8>().map(|v| RangeGeneric::from(v..=v)))?,
        )),
        None => Err(anyhow::anyhow!("no \":\" delimeter found")),
    }
}

#[derive(Default)]
pub(super) struct MixedEffect {}

impl CommandTrait for MixedEffect {
    fn name(&self) -> &'static str {
        "effect"
    }

    fn command(&self) -> Command {
        Command::new(self.name())
            .visible_alias("effect-list")
            .about("Mixed effects configuration")
            .defer(|cmd| {
                cmd.subcommands([
                    Command::new("info")
                        .visible_alias("show")
                        .about("Show mixed effects configuration (default command)"),
                    Command::new("set")
                        .about("Set an effect for a region")
                        .args([Arg::new("reg_effect").help("region and effect to set, ranges may be used for effect (ex: .. to set all effects)")
                            .required(true)
                            .help("Region and effect to set")
                            .value_parser(value_parser!(u8))]),

                ])
            })
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;

        match args.subcommand() {
            Some(("set", args)) => {
                let info = proto.get_mixed_info()?;
                let region_count = info.get_region_count();
                let effect_count = info.get_effects_per_region();
                if let Some(err) = args.get_many::<RegionEffectArg>("key").unwrap().find_map(
                    |(region, effect)| {
                        if *region >= region_count {
                            Some(anyhow!(
                                "invalid region: {region} (region_count={region_count})"
                            ))
                        } else if effect.end() >= effect_count && !matches!(
                            effect,
                            RangeGeneric::RangeFrom(_) | RangeGeneric::RangeFull
                        ) {
                            Some(anyhow!(
                                "invalid effect index: {effect} (effect_per_region={effect_count})"
                            ))
                        } else {
                            None
                        }
                    },
                ) {
                    return Err(err);
                }
                todo!()
            }
            _ => {
                let info = proto.get_mixed_info()?;
                println!("{}", "RGB Mixed Effects".blue().bold().underline());
                for region in 0..info.get_region_count() {
                    let effects = proto.get_mixed_effects(region)?;
                    println!("{}", format!("Region {region}:").bold().underline());
                    for (idx, effect) in effects.effects.iter().enumerate() {
                        if effect.is_empty() {
                            continue;
                        }
                        println!("{}", format!("  Effect Index {idx}:").bold());
                        print_list!(
                            ("    Effect Number", effect.effect),
                            (
                                "    Hue / Saturation",
                                format!("{} / {}", effect.hue, effect.saturation)
                            ),
                            (
                                "    Color (approx)",
                                csscolorparser::Color::from(VKHsv {
                                    hue: effect.hue,
                                    saturation: effect.saturation,
                                    value: 255
                                })
                            ),
                            ("    Speed", effect.speed),
                            ("    Time", effect.time)
                        );
                    }
                }
            }
        }
        Ok(())
    }
}
