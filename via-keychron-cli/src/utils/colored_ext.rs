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

use colored::Colorize;
use std::fmt::Display;
use via_protocol_keychron::VKHsv;

pub struct Colored<'a, T>(pub &'a T);

impl Display for Colored<'_, csscolorparser::Color> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let rgb = self.0.to_rgba8();
        let color = colored::Color::TrueColor {
            r: rgb[0],
            g: rgb[1],
            b: rgb[2],
        };
        write!(f, "{}", self.0.to_string().color(color),)
    }
}

pub fn vkhsv_to_colored(vkhsv: &VKHsv) -> colored::Color {
    let rgb = csscolorparser::Color::from(vkhsv);
    colored::Color::TrueColor {
        r: rgb.to_rgba8()[0],
        g: rgb.to_rgba8()[1],
        b: rgb.to_rgba8()[2],
    }
}
