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

/* to eliminate this from coverage stats */
mod tests {

    static DEVICE_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^  (?<name>.*) \((?<usb_id>[0-9a-f]{4}:[0-9a-f]{4})\) (?<uuid>[0-9A-F]+)$")
            .unwrap()
    });
    const VK_BIN: &str = std::env!("CARGO_BIN_EXE_vk");

    use std::{process::Command, sync::LazyLock};

    use anyhow::{Result, anyhow};
    use regex::Regex;
    use serial_test::file_serial;

    #[test]
    #[file_serial(device)]
    fn device_list() -> Result<()> {
        let ret = Command::new(VK_BIN).args(["list"]).output()?;
        assert!(ret.status.success(), "failed to run command");
        let output = str::from_utf8(&ret.stdout)?;
        let keyboards = output.lines().map(String::from).collect::<Vec<_>>();
        assert!(!keyboards.is_empty());

        for keyboard in keyboards {
            assert!(
                DEVICE_RE.is_match(keyboard.as_str()),
                "invalid keyboard string: {keyboard:?}"
            );
        }
        Ok(())
    }

    fn get_keyboard() -> Result<String> {
        let ret = Command::new(VK_BIN).args(["list"]).output()?;
        assert!(ret.status.success(), "failed to run command");
        let output = str::from_utf8(&ret.stdout)?;

        DEVICE_RE
            .captures(
                output
                    .lines()
                    .next()
                    .ok_or_else(|| anyhow!("no keyboard found"))?,
            )
            .ok_or_else(|| anyhow!("invalid keyboard string"))?
            .name("usb_id")
            .map(|m| m.as_str().to_string())
            .ok_or_else(|| anyhow!("failed to capture usb_id"))
    }

    #[test]
    #[file_serial(device)]
    fn find_keyboard() -> Result<()> {
        println!("keyboard found: {:?}", get_keyboard()?);
        Ok(())
    }

    #[test]
    #[file_serial(device)]
    fn keyboard_info() -> Result<()> {
        let kbd = get_keyboard()?;
        let ret = Command::new(VK_BIN)
            .args(["info", "--device", kbd.as_str()])
            .output()?;
        assert!(ret.status.success(), "failed to get device info");
        let output = str::from_utf8(&ret.stdout)?;

        for text in ["Device Info", "Serial Number"] {
            assert!(
                output.contains(text),
                "invalid output, {text:?} not found in {output:?}"
            );
        }
        Ok(())
    }
}
