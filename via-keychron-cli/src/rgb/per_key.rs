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
use colored::Colorize;
use hidapi::HidApi;
use via_protocol_keychron::{
    VKFeatures, VKHsv, VKRgbPerKeyConfig, VKRgbPerKeyType, VKRgbTrait, ViaKeychronProtocol,
};

use crate::{
    check_feature, find_keyboard, print_list, utils::{Colored, DisplayIter, RangeGeneric, vkhsv_to_colored, yaml_arg_parse, yaml_arg_parse_stdin},
};

type KeyColor = (RangeGeneric<u8>, VKHsv);

#[derive(Subcommand)]
enum PerKeyCommand {
    /// Get Per-Key configuration information
    Info,
    /// Show Per-Key layout
    #[command(alias = "show")]
    Layout {
        /// Show indexes rather than color-#[derive(Clone, Debug)]
        #[arg(long = "indexes", alias = "show-indexes")]
        indexes: bool,
    },
    /// Get a key color
    Get {
        /// Led to retrieve
        ///
        /// Ranges may be used (ex: `..` or `0..12`)
        #[arg(value_parser = yaml_arg_parse::<RangeGeneric<u8>>, required = true)]
        key: Vec<RangeGeneric<u8>>,

        /// Display output as yaml
        #[arg(long = "yaml", short = 'y')]
        yaml: bool,
    },
    /// Set a color to a key
    Set {
        /// Led and color to set
        ///
        /// Ranges may be used for the leds (ex: `..:red` or `0..12:#00ffff`)
        #[arg(value_parser = PerKey::parse_key_color)]
        key_color: Vec<KeyColor>,

        /// Set the Per-Key effect type
        #[arg(long = "type", short = 't')]
        #[arg(value_parser = yaml_arg_parse::<VKRgbPerKeyType>)]
        #[arg(long_help = PerKey::help_type())]
        r#type: Option<VKRgbPerKeyType>,

        #[arg(long = "yaml", short = 'y', default_missing_value = "-", num_args = 0..=1)]
        #[arg(group = "yaml_input")]
        #[arg(conflicts_with_all = ["key_color", "type"])]
        /// Set input as yaml
        ///
        /// Use `-` special value to use stdin
        yaml: Option<String>,
    },
}

/// Per-Key color configuration
#[derive(Args)]
#[command(alias = "pk")]
pub struct PerKey {
    #[command(subcommand)]
    command: PerKeyCommand,

    #[arg(from_global)]
    device: Option<String>,
}

impl PerKey {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKFeatures::KEYCHRON_RGB)?;

        match &self.command {
            PerKeyCommand::Set {
                key_color,
                r#type,
                yaml,
            } => {
                let led_count = proto.get_led_count()?;

                if let Some(yaml) = yaml {
                    let colors: BTreeMap<String, Vec<csscolorparser::Color>> =
                        yaml_arg_parse_stdin(yaml.as_str())?;

                    for (range, colors) in colors {
                        let range = yaml_arg_parse::<RangeGeneric<u8>>(range.as_str())?;
                        VKRgbPerKeyConfig {
                            start: range.start(),
                            config: colors.into_iter().map(VKHsv::from).collect(),
                        }
                        .send(&proto)?;
                    }
                } else {
                    if let Some(t) = r#type {
                        t.send(&proto)?;
                    }
                    for (led, _) in key_color {
                        if led.end() as usize >= led_count && led.is_upper_bounded() {
                            return Err(anyhow!(
                                "invalid led index: {led} (led_count={led_count})"
                            ));
                        }
                    }

                    for (key_arg, color) in key_color {
                        let key = match key_arg.is_upper_bounded() {
                            true => key_arg.clone(),
                            false => RangeGeneric::from(key_arg.start()..led_count as u8),
                        };

                        VKRgbPerKeyConfig {
                            start: key.start(),
                            config: vec![color.clone(); key.checked_len().unwrap() as usize],
                        }
                        .send(&proto)?;
                    }
                }
                Ok(())
            }
            PerKeyCommand::Get { key, yaml } => {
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

                    let colors: Box<dyn Iterator<Item = VKHsv>> = if let Some(len) =
                        key.checked_len()
                        && len as usize <= VKRgbPerKeyConfig::MAX_REQ_ITEMS
                    {
                        let part = VKRgbPerKeyConfig::load_part(&proto, key.start(), len)?;
                        Box::new(part.config.into_iter())
                    } else {
                        let part = VKRgbPerKeyConfig::load(&proto)?;
                        Box::new(
                            part.config
                                .into_iter()
                                .skip(key.start() as usize)
                                .take((key.end() - key.start()) as usize),
                        )
                    };

                    if *yaml {
                        println!(
                            "{}: {}",
                            yaml_serde::to_string(&key_arg.to_string())?.trim(),
                            DisplayIter::new(
                                colors.map(|v| format!("\"{}\"", csscolorparser::Color::from(v)))
                            )
                        );
                    } else {
                        Self::print_colors(colors);
                    }
                }
                Ok(())
            }
            PerKeyCommand::Info => {
                let pk_type = VKRgbPerKeyType::load(&proto)?;
                println!("{}", "RGB Per-Key Mode Info".blue().bold().underline());

                print_list!(("Per-Key Type", yaml_serde::to_string(&pk_type)?.trim()));
                Ok(())
            }
            PerKeyCommand::Layout { indexes } => {
                let rgb_layout = proto.get_rgb_layout()?;
                let config = VKRgbPerKeyConfig::load(&proto)?;
                println!("{}", "RGB Per-Key Layout".blue().bold().underline());
                for row in rgb_layout.matrix.iter() {
                    for col in row.iter() {
                        if *indexes {
                            match col {
                                Some(idx) if let Some(vkhsv) = config.config.get(*idx as usize) => {
                                    print!("{:^3} ", idx.to_string().on_color(vkhsv_to_colored(vkhsv)));
                                }
                                Some(_) => print!("{:^3} ", "?".red()),
                                None => print!("{:^3} ", "--".blue().dimmed()),
                            }
                        } else {
                            match col {
                                Some(idx) if let Some(vkhsv) = config.config.get(*idx as usize) => {
                                    print!("{:^7} ", Colored(&csscolorparser::Color::from(vkhsv)))
                                }
                                Some(_) => print!("{:^7} ", "?".red()),
                                None => print!("{:^7} ", "--".blue().dimmed()),
                            }
                        }
                    }
                    println!();
                }
                Ok(())
            }
        }
    }

    pub fn parse_key_color(value: &str) -> Result<KeyColor> {
        match value.split_once(':') {
            Some((led_index, region)) => Ok((
                yaml_serde::from_str::<RangeGeneric<u8>>(led_index)?,
                VKHsv::from(csscolorparser::parse(region)?),
            )),
            None => Err(anyhow::anyhow!("no \":\" delimeter found")),
        }
    }

    fn print_colors<K: IntoIterator<Item = VKHsv>>(colors: K) {
        let mut first = true;
        for color in colors.into_iter().map(csscolorparser::Color::from) {
            if first {
                print!("{}", Colored(&color));
                first = false;
            } else {
                print!(" {}", Colored(&color));
            }
        }
        println!();
    }

    fn help_type() -> String {
        format!(
            "available types: {}",
            DisplayIter::new(VKRgbPerKeyType::iter().map(|v| {
                yaml_serde::to_string(&v)
                    .unwrap_or_else(|_| "?".into())
                    .trim()
                    .to_string()
            }))
        )
    }
}
