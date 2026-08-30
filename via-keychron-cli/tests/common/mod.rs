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

// common is not always fully used
#![allow(dead_code)]

use std::{process::Command, sync::LazyLock};

use anyhow::{Result, anyhow};
use regex::Regex;
use via_protocol_keychron::VKFeatures;

pub const VK_BIN: &str = std::env!("CARGO_BIN_EXE_vk");
pub static DEVICE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^  (?<name>.*) \((?<usb_id>[0-9a-f]{4}:[0-9a-f]{4})\) (?<uuid>[0-9A-F]+)$")
        .unwrap()
});

pub fn vk_command() -> Command {
    let mut cmd = Command::new(VK_BIN);
    cmd.envs([("NO_COLOR", "1"), ("RUST_LOG", "")]);
    cmd
}

pub fn get_keyboard() -> Result<String> {
    let ret = Command::new(VK_BIN).args(["list"]).output()?;
    assert!(ret.status.success(), "failed to run command");
    let output = str::from_utf8(&ret.stdout)?;

    DEVICE_RE
        .captures(
            output
                .lines()
                .next()
                .ok_or_else(|| anyhow!("no keyboard found: {output:?}"))?,
        )
        .ok_or_else(|| anyhow!("invalid keyboard string: {output:?}"))?
        .name("usb_id")
        .map(|m| m.as_str().to_string())
        .ok_or_else(|| anyhow!("failed to capture usb_id"))
}

pub fn test_help_messages<
    K: AsRef<[impl AsRef<std::ffi::OsStr>]>,
    J: AsRef<[impl AsRef<std::ffi::OsStr>]>,
    C: AsRef<[J]>,
>(
    prefix: K,
    commands: C,
) -> Result<()> {
    for args in commands.as_ref().iter() {
        let ret = vk_command()
            .args(prefix.as_ref())
            .args(args.as_ref())
            .arg("-h")
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success());

        let ret = vk_command()
            .args(prefix.as_ref())
            .args(args.as_ref())
            .arg("--help")
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success());
    }
    Ok(())
}

pub fn test_command_output<
    K: AsRef<[impl AsRef<std::ffi::OsStr>]>,
    J: AsRef<[impl AsRef<str>]>,
    T: AsRef<[(K, J)]>,
>(
    test: T,
    has_feature: bool,
) -> Result<()> {
    for (command, messages) in test.as_ref() {
        let ret = vk_command().args(command.as_ref()).output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        if has_feature {
            assert!(ret.status.success());
            for txt in messages.as_ref() {
                assert!(out.contains(txt.as_ref()), "no {:?} found", txt.as_ref());
            }
        } else {
            assert!(!ret.status.success());
            assert!(err.contains("Feature not supported on this device"));
        }
    }
    Ok(())
}

pub fn check_feature(kbd: &str, feature: VKFeatures) -> Result<bool> {
    let ret = vk_command().args(["info", "--device", kbd]).output()?;
    assert!(ret.status.success(), "failed to get device info");
    let features = str::from_utf8(&ret.stdout)?
        .lines()
        .find(|l| l.starts_with("Features"))
        .expect("features not found");
    tracing::trace!(features);
    let feature = yaml_serde::to_string(&feature)?.trim().to_string();
    Ok(features.contains(feature.as_str()))
}

#[ctor::ctor(unsafe)]
fn setup() {
    use tracing_subscriber::{
        EnvFilter, Registry, fmt, layer::SubscriberExt, util::SubscriberInitExt,
    };
    Registry::default()
        .with(EnvFilter::from_default_env())
        .with(
            fmt::layer()
                .with_test_writer()
                .with_file(true)
                .with_line_number(true),
        )
        .init();
}
