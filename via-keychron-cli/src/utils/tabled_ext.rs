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

use tabled::{Table, settings};
use terminal_size::{Width, terminal_size_of};

pub trait TabledLayout {
    fn build_layout(self) -> Table;
}

impl TabledLayout for tabled::builder::Builder {
    fn build_layout(self) -> Table {
        let mut table = self.build();
        table
            .with(settings::Style::empty())
            .with(settings::Alignment::center());
        if let Some((Width(w), _)) = terminal_size_of(std::io::stdout()) {
            table.with(
                settings::Width::truncate(w as usize)
                    .priority(settings::peaker::Priority::right())
                    .suffix("..."),
            );
        }
        table
    }
}
