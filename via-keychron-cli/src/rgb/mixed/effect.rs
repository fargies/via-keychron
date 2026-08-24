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

use std::collections::HashMap;

use anyhow::{Result, anyhow};
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, value_parser};
use colored::Colorize;
use csscolorparser::Color;
use hidapi::HidApi;
use via_protocol_keychron::{
    VKFeatures, VKHsv, VKRgbMixedEffect, VKRgbMixedEffectList, VKRgbTrait, ViaKeychronProtocol,
};

use crate::{
    check_feature,
    command::CommandTrait,
    find_keyboard, print_list,
    utils::{RangeGeneric, yaml_arg_parse},
};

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

fn parse_color(value: &str) -> Result<VKHsv, anyhow::Error> {
    let color = csscolorparser::parse(value)?;
    Ok(VKHsv::from(color))
}

fn update_effect(effect: &mut VKRgbMixedEffect, args: &ArgMatches) {
    if let Some(index) = args.get_one::<u8>("effect") {
        effect.effect = *index;
    }
    if let Some(color) = args.get_one::<VKHsv>("color") {
        effect.hue = color.hue;
        effect.saturation = color.saturation;
    }
    if let Some(speed) = args.get_one::<u8>("speed") {
        effect.speed = *speed;
    }
    if let Some(time) = args.get_one::<u32>("time") {
        effect.time = *time;
    }
}

fn prepare_region_effect(
    args: &RegionEffectArg,
    region_count: u8,
    effect_count: u8,
) -> Result<RegionEffectArg> {
    let (region, effect_range) = args;
    if *region >= region_count {
        return Err(anyhow!(
            "invalid region: {region} (region_count={region_count})"
        ));
    }

    let effect_range = match effect_range.is_upper_bounded() {
        true if effect_range.end() >= effect_count => {
            return Err(anyhow!(
                "invalid effect index: {effect_range} (effect_per_region={effect_count})"
            ));
        }
        true => effect_range.clone(),
        false => RangeGeneric::from(effect_range.start()..effect_count),
    };
    Ok((*region, effect_range))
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
                let args = [
                    Arg::new("reg_effect")
                        .long_help("region and effect to set, ranges may be used for effect (ex: `0:..` to set all effects on region 0)")
                        .required(true)
                        .value_name("region:index")
                        .help("region and effect to set")
                        .value_parser(parse_region_effect_arg),
                    Arg::new("effect")
                        .long("effect").short('e')
                        .visible_alias("effect-number")
                        .help("effect to set").value_parser(value_parser!(u8)),
                    Arg::new("color")
                        .long("color").short('c')
                        .help("set effect color").value_parser(parse_color),
                    Arg::new("speed")
                        .long("speed").short('s')
                        .help("effect speed to set").value_parser(value_parser!(u8)),
                    Arg::new("time")
                        .long("time").short('t').visible_alias("duration")
                        .help("effect duration time to set").value_parser(value_parser!(u32)),
                ];
                cmd.subcommands([
                    Command::new("info")
                        .visible_alias("show")
                        .about("Show mixed effects configuration (default command)"),
                    Command::new("get").about("Get mixed effect info")
                        .args([Arg::new("reg_effect").long_help("region and effect to get, ranges may be used for effect (ex: `0:..` to get all effects on region 0)")
                        .required(true)
                        .num_args(1..)
                        .value_name("region:index")
                        .help("region and effect to get")
                        .value_parser(parse_region_effect_arg),
                        Arg::new("yaml").long("yaml").short('y').help("display output as yaml").action(ArgAction::SetTrue)]),
                    Command::new("set")
                        .about("Set effects for a region (resets values)")
                        .args(args.iter())
                        .arg( Arg::new("yaml").long("yaml").short('y')
                            .num_args(0..=1).default_missing_value("-")
                            .help("set input as yaml, use `-` special value to use stdin"))
                        .group(ArgGroup::new("yaml_input").args(["yaml"]).conflicts_with_all(["reg_effect", "effect", "color", "speed", "time"])),
                    Command::new("update")
                        .about("Update effects for a region")
                        .args(args.iter())
                ])
            })
    }

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()> {
        let kbd = find_keyboard(hid, args.get_one::<String>("device"))?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;

        match args.subcommand() {
            Some(("get", args)) => {
                let info = proto.get_mixed_info()?;
                let region_count = info.get_region_count();
                let effects_per_region = info.get_effects_per_region();

                let mut map = match args.get_flag("yaml") {
                    true => Some(yaml_serde::value::Mapping::new()),
                    false => None,
                };
                const TITLES: &[&str] = &[
                    "region:effect",
                    "effect_num",
                    "color (hue/sat.)",
                    "speed",
                    "time",
                ];
                if map.is_none() {
                    for (idx, title) in TITLES.iter().enumerate() {
                        if idx == 0 {
                            print!("{}", title.bold().underline());
                        } else {
                            print!(" {}", title.bold().underline());
                        }
                    }
                    println!();
                }

                for reg_effect in args.get_many("reg_effect").unwrap() {
                    let (region, effect_range) =
                        prepare_region_effect(reg_effect, region_count, effects_per_region)?;

                    let region_str = region.to_string();
                    for (idx, effect) in proto.get_mixed_effects(region)?.effects
                        [effect_range.start() as usize..=effect_range.end() as usize]
                        .iter()
                        .enumerate()
                    {
                        if let Some(map) = map.as_mut() {
                            let reg = match map.get_mut(&region_str) {
                                Some(reg) => reg,
                                None => {
                                    map.insert(
                                        region_str.clone().into(),
                                        yaml_serde::value::Mapping::new().into(),
                                    );
                                    map.get_mut(&region_str).unwrap()
                                }
                            };
                            reg.as_mapping_mut().unwrap().insert(
                                (idx + effect_range.start() as usize).to_string().into(),
                                yaml_serde::to_value(effect)?,
                            );
                        } else {
                            println!(
                                "{0:^5$} {1:^6$} {2:^7$} {3:^8$} {4:^9$}",
                                format!("{region_str}:{}", idx + effect_range.start() as usize),
                                effect.effect,
                                Color::from(VKHsv {
                                    hue: effect.hue,
                                    saturation: effect.saturation,
                                    value: 255
                                })
                                .to_string(),
                                effect.speed,
                                effect.time,
                                TITLES[0].len(),
                                TITLES[1].len(),
                                TITLES[2].len(),
                                TITLES[3].len(),
                                TITLES[4].len(),
                            );
                        }
                    }
                }
                if let Some(value) = map.as_ref() {
                    println!("{}", yaml_serde::to_string(&value)?);
                }
            }
            Some(("set", args)) => {
                let info = proto.get_mixed_info()?;
                if let Some(yaml) = args.get_one::<String>("yaml") {
                    let effects: HashMap<String, HashMap<String, VKRgbMixedEffect>> =
                        yaml_arg_parse(yaml.as_str())?;

                    for (region, effects) in effects.iter() {
                        let region = region.parse::<u8>()?;
                        for (start, effect) in effects.iter() {
                            let start = start.parse::<u8>()?;
                            VKRgbMixedEffectList {
                                region,
                                start,
                                effects: [effect.clone()].into(),
                            }
                            .send(&proto)?;
                        }
                    }
                } else {
                    let (region, effect_range) = prepare_region_effect(
                        args.get_one::<RegionEffectArg>("reg_effect").unwrap(),
                        info.get_region_count(),
                        info.get_effects_per_region(),
                    )?;

                    let mut effect = VKRgbMixedEffect::default();
                    update_effect(&mut effect, args);

                    VKRgbMixedEffectList {
                        region,
                        start: effect_range.start(),
                        effects: vec![effect; effect_range.checked_len().unwrap() as usize],
                    }
                    .send(&proto)?;
                }
            }
            Some(("update", args)) => {
                let info = proto.get_mixed_info()?;
                let (region, effect_range) = prepare_region_effect(
                    args.get_one::<RegionEffectArg>("reg_effect").unwrap(),
                    info.get_region_count(),
                    info.get_effects_per_region(),
                )?;
                let mut effect_range = effect_range.iter();

                while let Some(start) = effect_range.next() {
                    let mut count = 1;
                    for _ in 1..VKRgbMixedEffectList::MAX_REQ_ITEMS {
                        match effect_range.next() {
                            Some(_) => count += 1,
                            None => break,
                        }
                    }
                    let mut part =
                        VKRgbMixedEffectList::load_part(&proto, region, start, count as u8)?;
                    for effect in part.effects.iter_mut() {
                        update_effect(effect, args);
                    }
                    part.send(&proto)?;
                }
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
