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

use std::collections::BTreeMap;

use anyhow::{Result, anyhow};
use clap::{Args, Subcommand};
use colored::{Color, Colorize};
use hidapi::HidApi;
use via_protocol_keychron::{VKFeatures, VKRgbMixedRegions, VKRgbTrait, ViaKeychronProtocol};

use crate::{
    check_feature, find_keyboard,
    utils::{DisplayIter, RangeGeneric, yaml_arg_parse_stdin},
};

type KeyRegionArg = (RangeGeneric<u8>, u8);

#[derive(Subcommand, Default)]
enum MixedLayoutCommand {
    /// Show mixed regions layout (default command)
    #[default]
    #[command(alias = "show")]
    Info,
    /// Set a key in a region
    Set {
        /// Leds to assign to regions
        ///
        /// Ranges may be used for led_index (ex: ..20:1 or 5..=8:1)
        #[arg(value_parser = MixedLayout::parse_key_region, value_name = "led_index:region")]
        key: Vec<KeyRegionArg>,

        #[arg(long = "yaml", short = 'y', default_missing_value = "-", num_args = 0..=1)]
        #[arg(group = "yaml_input", conflicts_with = "key")]
        /// Set input as yaml
        ///
        /// Use `-` special value to use stdin
        yaml: Option<String>,
    },
    /// Get the region of a key
    Get {
        /// Leds to retrieve
        ///
        /// Ranges may be used (ex: ..20 or 5..=8)
        #[arg(value_parser = MixedLayout::parse_key, value_name = "led_index")]
        key: Vec<RangeGeneric<u8>>,

        /// Display output as yaml
        #[arg(long = "yaml", short = 'y')]
        yaml: bool,
    },
}

/// Mixed regions layout configuration
#[derive(Args)]
pub struct MixedLayout {
    #[command(subcommand)]
    command: Option<MixedLayoutCommand>,

    #[arg(from_global)]
    device: Option<String>,
}

impl MixedLayout {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;

        match &self.command {
            Some(MixedLayoutCommand::Get { key, yaml }) => {
                let led_count = proto.get_led_count()?;
                for led in key {
                    if led.end() as usize >= led_count && led.is_upper_bounded() {
                        return Err(anyhow!("invalid led index: {led} (led_count={led_count})"));
                    }
                }

                for key_arg in key {
                    let key = match key_arg.is_upper_bounded() {
                        true => key_arg.clone(),
                        false => RangeGeneric::from(key_arg.start()..led_count as u8),
                    };
                    if let Some(len) = key.checked_len()
                        && len as usize <= VKRgbMixedRegions::MAX_REQ_ITEMS
                    {
                        let part = VKRgbMixedRegions::load_part(&proto, key.start(), len)?;
                        if *yaml {
                            println!(
                                "{}: {}",
                                yaml_serde::to_string(&key_arg.to_string())?.trim(),
                                DisplayIter::new(&part.regions)
                            );
                        } else {
                            Self::print_region(part.regions.as_slice());
                        }
                    } else {
                        let part = VKRgbMixedRegions::load(&proto)?;
                        let end = (key.end() as usize).min(led_count - 1);
                        if *yaml {
                            println!(
                                "{}: {}",
                                yaml_serde::to_string(&key_arg.to_string())?.trim(),
                                DisplayIter::new(&part.regions[key.start() as usize..=end])
                            );
                        } else {
                            Self::print_region(&part.regions[key.start() as usize..=end]);
                        }
                    }
                }
            }
            Some(MixedLayoutCommand::Set { key, yaml }) => {
                let region_count = proto.get_mixed_info()?.get_region_count();
                let led_count = proto.get_led_count()?;

                if let Some(yaml) = yaml {
                    let effects: BTreeMap<String, Vec<u8>> = yaml_arg_parse_stdin(yaml.as_str())?;

                    for (led, regions) in effects {
                        let key = Self::parse_key(led.as_str())?;

                        if key.is_upper_bounded() && key.end() as usize >= led_count {
                            return Err(anyhow!(
                                "invalid led index: {led} (led_count={led_count})"
                            ));
                        }

                        VKRgbMixedRegions {
                            start: key.start(),
                            regions,
                        }
                        .send(&proto)?;
                    }
                } else {
                    /* validate args */
                    for (led, region) in key {
                        if *region >= region_count {
                            return Err(anyhow!(
                                "invalid region: {region} (region_count={region_count})"
                            ));
                        } else if led.end() as usize >= led_count && led.is_upper_bounded() {
                            return Err(anyhow!(
                                "invalid led index: {led} (led_count={led_count})"
                            ));
                        }
                    }

                    for (key, region) in key {
                        let start = key.start() as usize;
                        let len = key
                            .checked_len()
                            .map(|v| (v as usize).min(led_count - start))
                            .unwrap_or(led_count - start);
                        let region = VKRgbMixedRegions {
                            start: key.start(),
                            regions: vec![*region; len],
                        };
                        region.send(&proto)?;
                    }
                }
            }
            _ => {
                println!(
                    "{}",
                    "RGB Mixed Mode Regions Layout".blue().bold().underline()
                );
                const COLORS: [Color; 3] =
                    [Color::BrightYellow, Color::BrightCyan, Color::BrightMagenta];
                let rgb_layout = proto.get_rgb_layout()?;
                let regions = proto.get_mixed_regions()?;
                for row in rgb_layout.matrix.iter() {
                    for col in row.iter() {
                        match col {
                            Some(idx) => print!(
                                "{:^3} ",
                                regions.regions.get(*idx as usize).map_or_else(
                                    || "?".to_string().red(),
                                    |&reg| reg
                                        .to_string()
                                        .color(COLORS[reg as usize % COLORS.len()])
                                        .bold()
                                )
                            ),
                            None => print!("{}  ", "--".blue().dimmed()),
                        }
                    }
                    println!();
                }
            }
        }
        Ok(())
    }

    pub fn parse_key(value: &str) -> Result<RangeGeneric<u8>> {
        Ok(yaml_serde::from_str::<RangeGeneric<u8>>(value)
            .or_else(|_| value.parse::<u8>().map(|v| RangeGeneric::from(v..=v)))?)
    }

    pub fn parse_key_region(value: &str) -> Result<KeyRegionArg> {
        match value.split_once(':') {
            Some((led_index, region)) => Ok((
                yaml_serde::from_str::<RangeGeneric<u8>>(led_index)
                    .or_else(|_| led_index.parse::<u8>().map(|v| RangeGeneric::from(v..=v)))?,
                region.parse::<u8>()?,
            )),
            None => Err(anyhow::anyhow!("no \":\" delimeter found")),
        }
    }

    fn print_region(regions: &[u8]) {
        let mut first = true;
        for region in regions {
            if first {
                print!("{region}");
                first = false;
            } else {
                print!(" {region}");
            }
        }
        println!();
    }
}
