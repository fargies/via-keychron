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
    mod misc {
        use std::process::Command;

        use anyhow::Result;
        use serial_test::file_serial;
        use via_protocol_keychron::VKMiscFeatures;

        use crate::common::{get_keyboard, vk_command};

        fn check_feature(kbd: &str, feature: VKMiscFeatures) -> Result<bool> {
            let ret = vk_command().args(["info", "--device", kbd]).output()?;
            assert!(ret.status.success(), "failed to get device info");
            let features = str::from_utf8(&ret.stdout)?
                .lines()
                .find(|l| l.contains("Misc Features"))
                .expect("misc features not found");
            tracing::trace!(features);
            let feature = yaml_serde::to_string(&feature)?.trim().to_string();
            Ok(features.contains(feature.as_str()))
        }

        fn basic_test(
            kbd: &str,
            command: &str,
            feature: VKMiscFeatures,
            pattern: &str,
        ) -> Result<()> {
            let has_feature = check_feature(kbd, feature)?;

            tracing::debug!("running {command:?}");

            let ret = vk_command().args(["misc", command]).output()?;
            let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
            tracing::trace!(out, err);
            if has_feature {
                assert!(ret.status.success());
                assert!(out.contains(pattern));
            } else {
                assert!(!ret.status.success());
                assert!(err.contains("Feature not supported on this device"));
            }
            Ok(())
        }

        #[test]
        #[file_serial(device)]
        fn misc_basic() -> Result<()> {
            let kbd = get_keyboard()?;

            for (command, feature, pattern) in [
                ("debounce", VKMiscFeatures::DEBOUNCE, "Debounce Info"),
                ("dfu-info", VKMiscFeatures::DFU_INFO, "DFU Info"),
                ("language", VKMiscFeatures::LANGUAGE, "Language"),
                ("nkro", VKMiscFeatures::NKRO, "N-Key Rollover (NKRO) Info"),
                (
                    "report-rate",
                    VKMiscFeatures::REPORT_RATE,
                    "Report-rate Info",
                ),
                ("snap-click", VKMiscFeatures::SNAP_CLICK, "Snap-click Info"),
                (
                    "wireless-lpm",
                    VKMiscFeatures::WIRELESS_LPM,
                    "Wireless LPM Info",
                ),
            ] {
                basic_test(&kbd, command, feature, pattern)?;
            }
            Ok(())
        }
    }
}
