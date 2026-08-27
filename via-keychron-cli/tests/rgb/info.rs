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
        common::{get_keyboard, test_command_output},
        rgb::check_feature,
    };

    #[test]
    #[file_serial(device)]
    fn info() -> Result<()> {
        let kbd = get_keyboard()?;
        let has_feature = check_feature(&kbd, VKFeatures::KEYCHRON_RGB)?;

        test_command_output(
            [
                (
                    ["rgb", "layout", "--device", &kbd].as_slice(),
                    ["RGB Led Layout"].as_slice(),
                ),
                (
                    &["rgb", "info", "--device", &kbd],
                    &["RGB Info", "Led Count:"],
                ),
                (
                    &["rgb", "indicators", "--device", &kbd],
                    &["Indicators Info", "Color:"],
                ),
                (
                    &["rgb", "mixed", "info", "--device", &kbd],
                    &["RGB Mixed Mode Info", "Effects per Region:"],
                ),
            ],
            has_feature,
        )
    }
}
