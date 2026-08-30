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

use anyhow::{Result, anyhow};
use clap::{Args, Subcommand};
use colored::Colorize;
use via_protocol_keychron::{
    VKAnalogKeyConfig, VKAnalogKeyConfigMode, VKAnalogProfile, VKAnalogTrait, ViaKeychronProtocol,
};

use crate::{
    print_list,
    utils::{DisplayAsDebug, RangeGeneric, TabledLayout, yaml_arg_parse},
};

#[derive(Subcommand)]
enum KeyConfigCommand {
    /// Show analog layout
    ///
    /// Trigger levels are in [mm]
    Layout {},
    Get {
        /// Keys to retrieve
        ///
        /// Ranges may be used (ex: ..20 or 5..=8)
        #[arg(value_parser = yaml_arg_parse::<RangeGeneric<u8>>)]
        keys: Vec<RangeGeneric<u8>>,
    },
    Set {},
}

pub struct LayoutDisplay<'a, 'b>(VKAnalogKeyConfig<'a>, Option<&'b VKAnalogKeyConfig<'b>>);

impl From<LayoutDisplay<'_, '_>> for String {
    fn from(value: LayoutDisplay<'_, '_>) -> Self {
        value.to_string()
    }
}

impl std::fmt::Display for LayoutDisplay<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0.get_mode() {
            Ok(VKAnalogKeyConfigMode::Global) => {
                if let Some(global) = self.1 {
                    LayoutDisplay(global.clone(), None).fmt(f)
                } else {
                    write!(f, "{}", "Invalid".red().bold())
                }
            }
            Ok(VKAnalogKeyConfigMode::Regular) => write!(
                f,
                "{}",
                format!(
                    "{}",
                    self.0.get_actuation_point() as f32 / VKAnalogKeyConfig::MM_PER_UNIT
                )
                .blue()
                .bold()
            ),
            Ok(VKAnalogKeyConfigMode::Rapid) => write!(
                f,
                "{}",
                format!(
                    "{}:{}:{}",
                    (self.0.get_actuation_point() as f32 / VKAnalogKeyConfig::MM_PER_UNIT)
                        .to_string()
                        .blue(),
                    (self.0.get_rapid_trig_sen() as f32 / VKAnalogKeyConfig::MM_PER_UNIT)
                        .to_string()
                        .green(),
                    (self.0.get_rapid_trig_sen_deact() as f32 / VKAnalogKeyConfig::MM_PER_UNIT)
                        .to_string()
                        .purple()
                )
                .bold()
            ),
            Ok(VKAnalogKeyConfigMode::DKS) => write!(f, "{}", "OKMC".normal()),
            Ok(VKAnalogKeyConfigMode::Gamepad) => write!(f, "{}", "Gamepad".normal()),
            Ok(VKAnalogKeyConfigMode::Toggle) => write!(f, "{}", "Toggle".normal()),
            Err(_) => write!(f, "{}", "Unknown".red().bold()),
        }
    }
}

/// Analog profile configuration
#[derive(Args)]
pub struct KeyConfig {
    #[command(subcommand)]
    command: KeyConfigCommand,

    /// Profile to use (default: current)
    #[arg(long = "profile", short = 'p', global = true)]
    profile: Option<u8>,
}

impl KeyConfig {
    pub fn execute(&self, proto: &ViaKeychronProtocol) -> Result<()> {
        match &self.command {
            KeyConfigCommand::Layout {} => {
                let profile = self.get_profile(proto, self.profile)?;

                println!("{}", "Analog Profile Layout".blue().bold().underline());
                let mut builder =
                    tabled::builder::Builder::with_capacity(profile.row_count, profile.col_count);
                let global = profile.get_global_key_config()?;

                for row in 0..profile.row_count {
                    builder.push_record((0..profile.col_count).map(|col| {
                        let key_config = profile
                            .get_key_config(row * profile.col_count + col)
                            .unwrap();
                        LayoutDisplay(key_config, Some(&global))
                    }));
                }
                println!("{}", builder.build_layout());
            }
            KeyConfigCommand::Get { keys } => {
                let info = proto.get_analog_info()?;
                let key_count = info.profile_info.get_key_count();
                let profile = self.get_profile(proto, self.profile)?;

                for range in keys {
                    if range.end() as usize >= key_count && range.is_upper_bounded() {
                        return Err(anyhow!(
                            "invalid key index: {range} (key_count={key_count})"
                        ));
                    }
                }

                let global = profile.get_global_key_config()?;
                for range_arg in keys {
                    let range = match range_arg.is_upper_bounded() {
                        true => range_arg.clone(),
                        false => RangeGeneric::from(range_arg.start()..key_count as u8),
                    };
                    for key in range.iter() {
                        let key_config = profile.get_key_config(key as usize)?;

                        println!("{}", format!("Key {key}:").bold());
                        let mode = key_config.get_mode()?;
                        match mode {
                            VKAnalogKeyConfigMode::Global => {
                                print_list!(
                                    ("  Mode", DisplayAsDebug::Borrowed(&mode)),
                                    (
                                        "  Actuation Point",
                                        format!(
                                            "{} mm",
                                            global.get_actuation_point() as f32
                                                / VKAnalogKeyConfig::MM_PER_UNIT
                                        )
                                    )
                                );
                            }
                            VKAnalogKeyConfigMode::Regular => {
                                print_list!(
                                    ("  Mode", DisplayAsDebug::Borrowed(&mode)),
                                    (
                                        "  Actuation Point",
                                        format!(
                                            "{} mm",
                                            key_config.get_actuation_point() as f32
                                                / VKAnalogKeyConfig::MM_PER_UNIT
                                        )
                                    )
                                );
                            }
                            VKAnalogKeyConfigMode::Rapid => {
                                print_list!(
                                    ("  Mode", DisplayAsDebug::Borrowed(&mode)),
                                    (
                                        "  Actuation Point",
                                        format!(
                                            "{} mm",
                                            key_config.get_actuation_point() as f32
                                                / VKAnalogKeyConfig::MM_PER_UNIT
                                        )
                                    ),
                                    (
                                        "  Rapid Trigger Activation",
                                        format!(
                                            "{} mm",
                                            key_config.get_rapid_trig_sen() as f32
                                                / VKAnalogKeyConfig::MM_PER_UNIT
                                        )
                                    ),
                                    (
                                        "  Rapid Trigger Deactivation",
                                        format!(
                                            "{} mm",
                                            key_config.get_rapid_trig_sen_deact() as f32
                                                / VKAnalogKeyConfig::MM_PER_UNIT
                                        )
                                    )
                                );
                            }
                            VKAnalogKeyConfigMode::DKS => todo!(),
                            VKAnalogKeyConfigMode::Gamepad => todo!(),
                            VKAnalogKeyConfigMode::Toggle => todo!(),
                        }
                    }
                }
            }
            KeyConfigCommand::Set {} => todo!(),
        }
        Ok(())
    }

    fn get_profile(
        &self,
        proto: &ViaKeychronProtocol,
        profile: Option<u8>,
    ) -> Result<VKAnalogProfile> {
        let info = proto.get_analog_info()?;
        let profile =
            profile.map_or_else(|| info.profile_info.get_current_profile(), |p| p as usize);
        if profile >= info.profile_info.get_profile_count() {
            Err(anyhow!("profile index out of bounds"))
        } else {
            Ok(VKAnalogProfile::load(proto, profile)?)
        }
    }
}
