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
    use anyhow::Result;
    use serial_test::file_serial;
    use via_protocol_keychron::VKFeatures;

    use crate::{
        common::{get_keyboard, vk_command},
        rgb::check_feature,
    };

    #[test]
    #[file_serial(device)]
    fn show() -> Result<()> {
        let kbd = get_keyboard()?;
        let has_feature = check_feature(&kbd, VKFeatures::KEYCHRON_RGB)?;

        let ret = vk_command()
            .args(["rgb", "mixed", "effect", "--device", &kbd])
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        if has_feature {
            assert!(ret.status.success());
            assert!(out.contains("RGB Mixed Effects"));
            assert!(out.lines().count() > 3);
        } else {
            assert!(!ret.status.success());
            assert!(err.contains("Feature not supported on this device"));
        }
        Ok(())
    }

    #[test]
    #[file_serial(device)]
    fn get_all() -> Result<()> {
        let kbd = get_keyboard()?;
        if !check_feature(&kbd, VKFeatures::KEYCHRON_RGB)? {
            tracing::warn!("feature not supported, skipping test");
            return Ok(());
        }

        let ret = vk_command()
            .args(["rgb", "--device", &kbd, "mixed", "effect", "get", "0:.."])
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success());
        assert!(out.contains("region:effect"));
        assert!(out.lines().count() > 2);
        Ok(())
    }

    fn load(kbd: &str) -> Result<String> {
        let ret = vk_command()
            .args([
                "rgb", "--device", kbd, "mixed", "effect", "get", "0:..", "--yaml",
            ])
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success());
        Ok(out.trim().to_string())
    }

    fn restore(kbd: &str, config: &str) -> Result<()> {
        let ret = vk_command()
            .args([
                "rgb", "--device", kbd, "mixed", "effect", "set", "--yaml", config,
            ])
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success());

        Ok(())
    }

    fn check_effects(kbd: &str, pattern: &str) -> Result<()> {
        let ret = vk_command()
            .args(["rgb", "--device", kbd, "mixed", "effect", "get", "0:.."])
            .output()?;
        let (out, _) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        for (idx, line) in out.lines().skip(1).enumerate() {
            let line =
                line.split_whitespace()
                    .fold(String::with_capacity(line.len()), |mut acc, val| {
                        if !acc.is_empty() {
                            acc.push(' ');
                        }
                        acc.push_str(val);
                        acc
                    });
            assert_eq!(line, format!("0:{idx} {pattern}"));
        }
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
                "rgb", "--device", &kbd, "mixed", "effect", "set", "0:..", "--color", "#ff0000",
                "--effect", "3", "--speed", "120", "--time", "30",
            ])
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success());

        check_effects(&kbd, "3 #ff0000 120 30")?;

        restore(&kbd, config.as_str())?;

        Ok(())
    }

    #[test]
    #[file_serial(device)]
    fn update() -> Result<()> {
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
                "rgb", "--device", &kbd, "mixed", "effect", "set", "0:..", "--color", "#ff0000",
                "--effect", "3", "--speed", "120", "--time", "30",
            ])
            .output()?;
        assert!(ret.status.success());

        let ret = vk_command()
            .args([
                "rgb", "--device", &kbd, "mixed", "effect", "update", "0:..", "--color", "#0000ff",
            ])
            .output()?;
        assert!(ret.status.success());

        check_effects(&kbd, "3 #0000ff 120 30")?;

        restore(&kbd, config.as_str())?;

        Ok(())
    }
}
