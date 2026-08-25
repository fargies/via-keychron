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
use hidapi::HidApi;
use via_protocol_keychron::{
    VKDebounceType, VKLanguageLayout, VKMiscFeatures, VKMiscTrait, VKSnapClickType,
    ViaKeychronProtocol,
};

use crate::{
    find_keyboard, print_list,
    utils::{DisplayIter, yaml_arg_parse},
};

pub fn check_feature(proto: &ViaKeychronProtocol, feature: VKMiscFeatures) -> Result<()> {
    if !proto.get_misc_info()?.features.contains(feature) {
        Err(anyhow!("Feature not supported on this device"))
    } else {
        Ok(())
    }
}

#[derive(Subcommand)]
enum MiscCommand {
    Debounce(Debounce),
    DfuInfo(DfuInfo),
    Language(Language),
    Nkro(Nkro),
    ReportRate(ReportRate),
    SnapClick(SnapClick),
    WirelessLpm(WirelessLpm),
}

/// Misc related operations
#[derive(Args)]
pub struct Misc {
    /// Keyboard device
    #[arg(global = true, long = "device", short = 'd')]
    device: Option<String>,

    #[command(subcommand)]
    command: MiscCommand,
}

impl Misc {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        match &self.command {
            MiscCommand::Debounce(d) => d.execute(hid),
            MiscCommand::DfuInfo(d) => d.execute(hid),
            MiscCommand::Language(d) => d.execute(hid),
            MiscCommand::Nkro(d) => d.execute(hid),
            MiscCommand::ReportRate(d) => d.execute(hid),
            MiscCommand::SnapClick(d) => d.execute(hid),
            MiscCommand::WirelessLpm(d) => d.execute(hid),
        }
    }
}

/// Debounce related configuration
#[derive(Args)]
struct Debounce {
    /// Debounce type to set
    #[arg(name = "type", long = "type")]
    #[arg(long_help = Self::help_debounce())]
    #[arg(value_parser = yaml_arg_parse::<VKDebounceType>)]
    r#type: Option<VKDebounceType>,

    /// Debounce delay to set
    #[arg(long = "time")]
    time: Option<u8>,

    #[arg(from_global)]
    device: Option<String>,
}

impl Debounce {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::DEBOUNCE)?;

        let mut debounce = proto.get_debounce()?;
        let mut send = false;

        if let Some(arg) = self.r#type {
            debounce.set_type(arg);
            send = true;
        }

        if let Some(arg) = self.time {
            debounce.set_time(arg);
            send = true;
        }

        let debounce = if send {
            debounce.send(&proto)?;
            proto.get_debounce()?
        } else {
            debounce
        };
        println!("{}", "Debounce Info".blue().bold().underline());
        print_list!(
            ("Type", yaml_serde::to_string(&debounce.get_type())?.trim()),
            ("Time", &debounce.get_time())
        );

        Ok(())
    }

    fn help_debounce() -> String {
        format!(
            "debounce type to set: {}",
            DisplayIter::new(VKDebounceType::iter().map(|v| {
                yaml_serde::to_string(&v)
                    .unwrap_or_else(|_| "?".into())
                    .trim()
                    .to_string()
            }))
        )
    }
}

/// Low-level micro-controller information
#[derive(Args)]
struct DfuInfo {
    #[arg(from_global)]
    device: Option<String>,
}

impl DfuInfo {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::DFU_INFO)?;

        let info = proto.get_dfu_info()?;
        println!("{}", "DFU Info".blue().bold().underline());
        print_list!(
            ("name", &info.name),
            ("chip", &yaml_serde::to_string(&info.chip)?.trim())
        );
        Ok(())
    }
}

/// Language setting information
#[derive(Args)]
struct Language {
    /// Language to set
    #[arg(long = "language", short = 'l', visible_alias = "lang")]
    #[arg(long_help = Self::help_lang())]
    #[arg(value_parser = yaml_arg_parse::<VKLanguageLayout>)]
    language: Option<VKLanguageLayout>,

    #[arg(from_global)]
    device: Option<String>,
}

impl Language {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::LANGUAGE)?;

        if let Some(ref arg) = self.language {
            proto.set_language(arg)?;
        }
        let value = proto.get_language()?;
        print_list!(("Language", yaml_serde::to_string(&value)?.trim()));
        Ok(())
    }

    fn help_lang() -> String {
        format!(
            "language type to set: {}",
            DisplayIter::new(VKLanguageLayout::iter().map(|v| {
                yaml_serde::to_string(&v)
                    .unwrap_or_else(|_| "?".into())
                    .trim()
                    .to_string()
            }))
        )
    }
}

/// N-Key Rollover (NKRO) configuration
#[derive(Args)]
struct Nkro {
    /// Enable/disable NKRO feature
    #[arg(long = "enable", visible_alias = "enabled")]
    #[arg(default_missing_value = "true", num_args = 0..=1)]
    enable: Option<bool>,

    /// Disable NKRO feature
    #[arg(long = "disable", conflicts_with = "enable")]
    disable: bool,

    #[arg(from_global)]
    device: Option<String>,
}

impl Nkro {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::NKRO)?;

        if let Some(arg) = self.enable.or(match self.disable {
            true => Some(false),
            false => None,
        }) {
            let mut nkro = proto.get_nkro()?;
            if !nkro.is_available() {
                return Err(anyhow!(
                    "Failed to set NKRO, feature not available on this device"
                ));
            }
            nkro.set_enabled(arg);
            proto.set_nkro(&nkro)?;
        }
        let nkro = proto.get_nkro()?;
        println!("{}", "N-Key Rollover (NKRO) Info".blue().bold().underline());
        print_list!(
            ("Enabled", nkro.is_enabled()),
            ("Available", nkro.is_available()),
            ("Adaptive", nkro.is_adaptive())
        );
        Ok(())
    }
}

/// Report-rate configuration
#[derive(Args)]
struct ReportRate {
    /// Divider to set
    #[arg(long = "div")]
    div: Option<u8>,

    #[arg(from_global)]
    device: Option<String>,
}

impl ReportRate {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::REPORT_RATE)?;

        if let Some(arg) = self.div {
            let mut value = proto.get_report_rate()?;

            value.set_div(arg);
            proto.set_report_rate(&value)?;
        }
        let value = proto.get_report_rate()?;
        println!("{}", "Report-rate Info".blue().bold().underline());
        print_list!(("Div", value.get_div()));
        Ok(())
    }
}

/// Snap-click configuration
#[derive(Args)]
struct SnapClick {
    #[command(subcommand)]
    command: Option<SnapClickCommand>,

    #[arg(from_global)]
    device: Option<String>,
}

#[derive(Default, Subcommand)]
enum SnapClickCommand {
    /// List all snap-clicks (default)
    #[default]
    List,
    /// Add a snap-click
    Add {
        /// Snap-click type to set
        #[arg(required = true, long_help = SnapClick::help_type())]
        #[arg(value_parser = yaml_arg_parse::<VKSnapClickType>)]
        r#type: VKSnapClickType,

        /// Keycodes to set
        #[arg(required = true, num_args(2..=2))]
        keycode: Vec<u8>,
    },
    /// Remove a snap-click
    Remove {
        /// Snap-click index to remove
        index: usize,
    },
}

impl SnapClick {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);

        check_feature(&proto, VKMiscFeatures::SNAP_CLICK)?;

        match &self.command {
            Some(SnapClickCommand::Add { r#type, keycode }) => {
                let mut value = proto.get_snap_click()?;
                match value
                    .config
                    .iter_mut()
                    .find(|v| v.snap_type == VKSnapClickType::None)
                {
                    Some(cfg) => {
                        cfg.snap_type = *r#type;
                        cfg.keycode = [keycode[0], keycode[1]];
                    }
                    None => return Err(anyhow!("Failed to add, no slots free")),
                }
                proto.set_snap_click(&value)?;
            }
            Some(SnapClickCommand::Remove { index }) => {
                let mut value = proto.get_snap_click()?;
                match value.config.get_mut(*index) {
                    Some(cfg) => {
                        cfg.snap_type = VKSnapClickType::None;
                        cfg.keycode.fill(0);
                    }
                    None => return Err(anyhow!("Failed to remove, index out of bounds")),
                }
                proto.set_snap_click(&value)?;
            }
            _ => {
                let value = proto.get_snap_click()?;
                println!("{}", "Snap-click Info".blue().bold().underline());
                for (num, value) in value.config.into_iter().enumerate() {
                    println!(
                        "{}: type: {} keycodes: [{}, {}]",
                        num.to_string().bold(),
                        yaml_serde::to_string(&value.snap_type)?.trim(),
                        yaml_serde::to_string(&value.keycode[0])?.trim(),
                        yaml_serde::to_string(&value.keycode[1])?.trim()
                    )
                }
            }
        }

        Ok(())
    }

    fn help_type() -> String {
        format!(
            "snap-click type to set: {}",
            DisplayIter::new(VKSnapClickType::iter().map(|v| {
                yaml_serde::to_string(&v)
                    .unwrap_or_else(|_| "?".into())
                    .trim()
                    .to_string()
            }))
        )
    }
}

/// Wireless LPM configuration
#[derive(Args)]
#[command(visible_alias = "lpm")]
struct WirelessLpm {
    /// Set backlit disable time
    #[arg(long = "backlit-disable-time")]
    #[arg(visible_aliases = ["backlit", "backlit-time", "backlit-idle-time"])]
    backlit: Option<u16>,

    /// Set connected idle time
    #[arg(long = "connected-idle-time")]
    #[arg(visible_aliases = ["connected", "idle-time", "idle"])]
    connected: Option<u16>,

    #[arg(from_global)]
    device: Option<String>,
}

impl WirelessLpm {
    pub fn execute(&self, hid: &HidApi) -> Result<()> {
        let kbd = find_keyboard(hid, self.device.as_ref())?;
        let proto = ViaKeychronProtocol::new(&kbd);
        check_feature(&proto, VKMiscFeatures::WIRELESS_LPM)?;

        let mut lpm = proto.get_wireless_lpm()?;
        let mut send = false;

        if let Some(value) = self.backlit {
            lpm.set_backlit_disable_time(value);
            send = true;
        }
        if let Some(value) = self.connected {
            lpm.set_connected_idle_time(value);
            send = true;
        }

        let lpm = if send {
            lpm.send(&proto)?;
            proto.get_wireless_lpm()?
        } else {
            lpm
        };
        println!("{}", "Wireless LPM Info".blue().bold().underline());
        print_list!(
            (
                "Backlit Disable Time [seconds]",
                lpm.get_backlit_disable_time()
            ),
            (
                "Connected Idle Time [seconds]",
                lpm.get_connected_idle_time()
            )
        );
        Ok(())
    }
}
