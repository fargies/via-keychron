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

mod rgb {
    use anyhow::Result;
    use via_protocol_keychron::VKFeatures;

    use crate::common::vk_command;

    mod mixed_effect;
    mod mixed_layout;
    mod per_key;
    mod info;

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
}
