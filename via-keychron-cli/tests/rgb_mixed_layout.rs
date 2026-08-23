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

mod common;

mod tests {
    mod rgb {
        use anyhow::Result;
        use serial_test::file_serial;
        use via_protocol_keychron::VKFeatures;

        use crate::common::{get_keyboard, vk_command};

        fn check_feature(kbd: &str, feature: VKFeatures) -> Result<bool> {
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

        #[test]
        #[file_serial(device)]
        fn show_layout() -> Result<()> {
            let kbd = get_keyboard()?;
            let has_feature = check_feature(&kbd, VKFeatures::KEYCHRON_RGB)?;

            let ret = vk_command()
                .args(["rgb", "mixed", "layout", "--device", &kbd])
                .output()?;
            let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
            tracing::trace!(out, err);
            if has_feature {
                assert!(ret.status.success());
                assert!(out.contains("RGB Mixed Mode Regions Layout"));
                assert!(out.lines().count() > 2);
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
                .args(["rgb", "--device", &kbd, "mixed", "layout", "get", ".."])
                .output()?;
            let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
            tracing::trace!(out, err);
            assert!(ret.status.success());
            assert_eq!(out.lines().count(), 1);
            Ok(())
        }

        fn load(kbd: &str) -> Result<String> {
            let ret = vk_command()
                .args(["rgb", "--device", kbd, "mixed", "layout", "get", ".."])
                .output()?;
            let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
            tracing::trace!(out, err);
            assert!(ret.status.success());
            Ok(out.trim().to_string())
        }

        fn restore(kbd: &str, config: &str) -> Result<()> {
            let mut args: Vec<String> = Vec::with_capacity(255);
            args.extend(["rgb", "--device", kbd, "mixed", "layout", "set"].map(|v| v.to_string()));
            for (idx, region) in config.split(' ').enumerate() {
                args.push(format!("{idx}:{region}"));
            }
            let ret = vk_command().args(args).output()?;
            let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
            tracing::trace!(out, err);
            assert!(ret.status.success());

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
                    "rgb", "--device", &kbd, "mixed", "layout", "set", "..:0", "20..:1", "..20:1",
                ])
                .output()?;
            let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
            tracing::trace!(out, err);
            assert!(ret.status.success());
            {
                let config = load(&kbd)?;
                assert_eq!(format!("1{}", " 1".repeat(config.len() / 2)), config);
            }

            restore(&kbd, config.as_str())?;

            Ok(())
        }
    }
}
