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

/* to eliminate this from coverage stats */
mod tests {
    use anyhow::Result;
    use serial_test::file_serial;

    use crate::common::{DEVICE_RE, get_keyboard, vk_command};

    #[test]
    #[file_serial(device)]
    fn device_list() -> Result<()> {
        let ret = vk_command().args(["list"]).output()?;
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
        let ret = vk_command()
            .args(["info", "--device", kbd.as_str()])
            .output()?;
        let (out, err) = (str::from_utf8(&ret.stdout)?, str::from_utf8(&ret.stderr)?);
        tracing::trace!(out, err);
        assert!(ret.status.success(), "failed to get device info");

        for text in ["Device Info", "Serial Number"] {
            assert!(
                out.contains(text),
                "invalid output, {text:?} not found in {out:?}"
            );
        }
        Ok(())
    }
}
