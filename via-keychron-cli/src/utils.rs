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

mod range;
pub(crate) use range::RangeGeneric;

mod clap_ext;
pub(crate) use clap_ext::*;

mod colored_ext;
pub(crate) use colored_ext::*;

mod tabled_ext;
pub(crate) use tabled_ext::*;

pub(crate) enum DisplayAsDebug<'a, T> {
    Borrowed(&'a T),
    Owned(T),
}

impl<'a, T> std::fmt::Display for DisplayAsDebug<'a, T>
where
    T: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DisplayAsDebug::Borrowed(value) => value.fmt(f),
            DisplayAsDebug::Owned(value) => value.fmt(f),
        }
    }
}

impl<'a, T> std::fmt::Debug for DisplayAsDebug<'a, T>
where
    T: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DisplayAsDebug::Borrowed(value) => value.fmt(f),
            DisplayAsDebug::Owned(value) => value.fmt(f),
        }
    }
}

pub(crate) struct DisplayIter<T>(pub std::cell::Cell<Option<T>>);

impl<T> DisplayIter<T> {
    pub fn new(value: T) -> Self {
        Self(std::cell::Cell::new(Some(value)))
    }
}

impl<T> std::fmt::Debug for DisplayIter<T>
where
    T: IntoIterator,
    T::Item: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut list = f.debug_list();

        if let Some(iterable) = self.0.replace(None) {
            for i in iterable.into_iter() {
                list.entry(&i);
            }
        }
        list.finish()
    }
}

impl<T> std::fmt::Display for DisplayIter<T>
where
    T: IntoIterator,
    T::Item: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut list = f.debug_list();

        if let Some(iterable) = self.0.replace(None) {
            for i in iterable.into_iter() {
                list.entry(&DisplayAsDebug::Owned(i));
            }
        }
        list.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_as_debug() {
        let value = "test";

        /* use Debug to Display */
        assert_eq!(format!("{}", DisplayAsDebug::Borrowed(&value)), "\"test\"");
        assert_eq!(
            format!("{}", DisplayAsDebug::Owned(value.to_string())),
            "\"test\""
        );

        /* the other way arround, use Display to Debug */
        assert_eq!(format!("{:?}", DisplayAsDebug::Borrowed(&value)), "test");
        assert_eq!(
            format!("{:?}", DisplayAsDebug::Owned(value.to_string())),
            "test"
        );
    }

    #[test]
    fn display_iter() {
        let values = [1, 2, 3, 4];

        assert_eq!(
            format!(
                "{} {:?}",
                DisplayIter::new(values.iter()),
                DisplayIter::new(values.iter())
            )
            .as_str(),
            "[1, 2, 3, 4] [1, 2, 3, 4]"
        );
    }
}
