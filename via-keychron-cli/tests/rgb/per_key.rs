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

mod tests {
    use std::{io::Write, process::Stdio};

    use anyhow::Result;
    use serial_test::file_serial;
    use via_protocol_keychron::VKFeatures;

    use crate::{
        common::{get_keyboard, test_help_messages, vk_command},
        rgb::check_feature,
    };

    #[test]
    #[file_serial(device)]
    fn info() -> Result<()> {
        let kbd = get_keyboard()?;
        let has_feature = check_feature(&kbd, VKFeatures::KEYCHRON_RGB)?;

        for (command, txt) in [
            (
                ["rgb", "pk", "layout", "--device", &kbd].as_slice(),
                ["RGB Per-Key Layout"].as_slice(),
            ),
            (
                &["rgb", "pk", "info", "--device", &kbd],
                &["RGB Per-Key Mode Info", "Type:"],
            ),
        ] {
            let ret = vk_command().args(command).output()?;
            let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
            tracing::trace!(out, err);
            if has_feature {
                assert!(ret.status.success());
                for txt in txt {
                    assert!(out.contains(txt), "no {txt:?} found");
                }
            } else {
                assert!(!ret.status.success());
                assert!(err.contains("Feature not supported on this device"));
            }
        }
        Ok(())
    }

    fn load(kbd: &str) -> Result<String> {
        let ret = vk_command()
            .args(["rgb", "per-key", "get", "-y", "..", "--device", kbd])
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success());
        Ok(out.trim().to_string())
    }

    fn restore(kbd: &str, config: &str) -> Result<()> {
        let mut ret = vk_command()
            .args(["rgb", "per-key", "set", "-y", "--device", kbd])
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        if let Err(err) = ret.stdin.as_ref().unwrap().write_all(config.as_bytes()) {
            let _ = ret.kill();
            let _ = ret.wait();
            return Err(err.into());
        }

        assert!(ret.wait()?.success());
        Ok(())
    }

    #[test]
    #[file_serial(device)]
    fn set_all() -> Result<()> {
        let kbd = get_keyboard()?;
        if !check_feature(&kbd, VKFeatures::KEYCHRON_RGB)? {
            tracing::warn!("feature not supported, skipping test");
            return Ok(());
        }

        let config = load(&kbd)?;
        // ensure we can restore
        restore(&kbd, config.as_str())?;

        let ret = vk_command()
            .args([
                "rgb",
                "--device",
                &kbd,
                "pk",
                "set",
                "..:pink",
                "20..:yellow",
                "..20:#112233",
            ])
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success());

        let ret = vk_command()
            .args(["rgb", "--device", &kbd, "pk", "get", "..", "20..", "..20"])
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success());

        restore(&kbd, config.as_str())?;

        Ok(())
    }

    #[test]
    fn help() -> Result<()> {
        test_help_messages(
            ["rgb", "pk"],
            [[].as_slice(), &["layout"], &["info"], &["get"], &["set"]],
        )
    }
}
