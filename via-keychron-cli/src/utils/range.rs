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
** Created on: 2025-05-19T15:49:48
** Author: Sylvain Fargier <fargier.sylvain@gmail.com>
*/

use std::{
    fmt::Display,
    marker::PhantomData,
    ops::{Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive},
    str::FromStr,
};

use num_traits::{Bounded, CheckedAdd, Num};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// Item suitable for RangeGeneric
pub trait RangeItem: Num + Copy + Bounded + PartialOrd + CheckedAdd {}

impl<U> RangeItem for U where U: Num + Copy + Bounded + PartialOrd + CheckedAdd {}

/// Generic range implementation
///
/// Meant to be easily (de)serialized
#[derive(Debug, Clone)]
pub enum RangeGeneric<U: RangeItem> {
    /// Range : `[ start, end [`
    Range(Range<U>),
    /// RangeFrom : `[ start, U::max_value() ]`
    RangeFrom(RangeFrom<U>),
    /// RangeFull : `[ U::min_value(), U::max_value() ]`
    RangeFull,
    /// RangeInclusive : `[ start, end ]`
    RangeInclusive(RangeInclusive<U>),
    /// RangeTo : `[ U::min_value(), end [`
    RangeTo(RangeTo<U>),
    /// RangeToInclusive : `[ U::min_value(), end ]`
    RangeToInclusive(RangeToInclusive<U>),
}

impl<U> PartialEq<RangeGeneric<U>> for RangeGeneric<U>
where
    U: RangeItem,
{
    fn eq(&self, other: &RangeGeneric<U>) -> bool {
        self.start() == other.start() && self.end() == other.end()
    }
}

impl<U: RangeItem> RangeGeneric<U> {
    /// Range inclusive start
    pub fn start(&self) -> U {
        match self {
            RangeGeneric::Range(range) => range.start,
            RangeGeneric::RangeFrom(range) => range.start,
            RangeGeneric::RangeInclusive(range) => *range.start(),
            RangeGeneric::RangeTo(_)
            | RangeGeneric::RangeFull
            | RangeGeneric::RangeToInclusive(_) => U::min_value(),
        }
    }

    /// Range inclusive end
    pub fn end(&self) -> U {
        match self {
            RangeGeneric::Range(range) => range.end - U::one(),
            RangeGeneric::RangeInclusive(range) => *range.end(),
            RangeGeneric::RangeTo(range) => range.end - U::one(),
            RangeGeneric::RangeToInclusive(range) => range.end,
            RangeGeneric::RangeFrom(_) | RangeGeneric::RangeFull => U::max_value(),
        }
    }

    /// Iterate on a range
    ///
    /// `Step` trait is still experimental, so implemented a custom iterator
    pub fn iter(&self) -> RangeWrapperIterator<U> {
        RangeWrapperIterator::from(self)
    }

    /// Test if range is empty
    pub fn is_empty(&self) -> bool {
        match self {
            RangeGeneric::Range(range) => range.is_empty(),

            RangeGeneric::RangeFull => false,
            RangeGeneric::RangeInclusive(range) => range.is_empty(),
            RangeGeneric::RangeTo(_)
            | RangeGeneric::RangeToInclusive(_)
            | RangeGeneric::RangeFrom(_) => false,
        }
    }

    /// Test if range contains the given element
    pub fn contains(&self, item: &U) -> bool {
        match self {
            RangeGeneric::Range(range) => range.contains(item),
            RangeGeneric::RangeFrom(range) => range.contains(item),
            RangeGeneric::RangeFull => true,
            RangeGeneric::RangeInclusive(range) => range.contains(item),
            RangeGeneric::RangeTo(range) => range.contains(item),
            RangeGeneric::RangeToInclusive(range) => range.contains(item),
        }
    }

    /// Range length
    ///
    /// This may will return non for full ranges where the length may not be
    /// expressed with its own type: ex `RangeGeneric::from(..).len()`
    /// -> unbounded range on usize, has `usize::max() + 1` values
    pub fn checked_len(&self) -> Option<U> {
        let start = self.start();
        let end = self.end();
        if start <= end {
            end.sub(start).checked_add(&U::one())
        } else {
            Some(U::zero())
        }
    }

    /// Check if the range is upper bounded
    ///
    /// Convenient if you don't want to cover the entire range still using [RangeGeneic::end]
    pub fn is_upper_bounded(&self) -> bool {
        !matches!(self, RangeGeneric::RangeFrom(_) | RangeGeneric::RangeFull)
    }
}

impl<U: RangeItem> From<RangeGeneric<U>> for RangeInclusive<U> {
    fn from(value: RangeGeneric<U>) -> Self {
        match value {
            RangeGeneric::Range(range) => range.start..=(range.end - U::one()),
            RangeGeneric::RangeFrom(range_from) => range_from.start..=U::max_value(),
            RangeGeneric::RangeFull => U::min_value()..=U::max_value(),
            RangeGeneric::RangeInclusive(range_inclusive) => range_inclusive,
            RangeGeneric::RangeTo(range_to) => U::min_value()..=(range_to.end - U::one()),
            RangeGeneric::RangeToInclusive(range_to) => U::min_value()..=range_to.end,
        }
    }
}

/// Iterator for RangeWrapper
///
/// Some Ranges don't have an iterator
pub struct RangeWrapperIterator<U>
where
    U: Bounded,
{
    end: U,
    current: Option<U>,
}

impl<U: RangeItem> From<&RangeGeneric<U>> for RangeWrapperIterator<U> {
    fn from(value: &RangeGeneric<U>) -> Self {
        let start = value.start();
        let end = value.end();
        RangeWrapperIterator {
            end,
            current: if start <= end { Some(start) } else { None },
        }
    }
}

impl<U: RangeItem> Iterator for RangeWrapperIterator<U> {
    type Item = U;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(value) = self.current {
            let ret = value;
            self.current = match value == self.end {
                true => None,
                false => Some(ret + U::one()),
            };
            Some(ret)
        } else {
            None
        }
    }
}

impl<U: std::fmt::Display + RangeItem> Display for RangeGeneric<U> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.end() == self.start() {
            write!(f, "{}", self.start())
        } else {
            match self {
                RangeGeneric::Range(range) => write!(f, "{}..{}", range.start, range.end),
                RangeGeneric::RangeFrom(range) => write!(f, "{}..", range.start),
                RangeGeneric::RangeFull => write!(f, ".."),
                RangeGeneric::RangeInclusive(range) => {
                    write!(f, "{}..={}", range.start(), range.end())
                }
                RangeGeneric::RangeTo(range) => write!(f, "..{}", range.end),
                RangeGeneric::RangeToInclusive(range) => write!(f, "..={}", range.end),
            }
        }
    }
}

impl<U: std::fmt::Display + RangeItem> Serialize for RangeGeneric<U> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<U: RangeItem> From<Range<U>> for RangeGeneric<U> {
    fn from(value: Range<U>) -> Self {
        RangeGeneric::Range(value)
    }
}

impl<U: RangeItem> From<RangeFrom<U>> for RangeGeneric<U> {
    fn from(value: RangeFrom<U>) -> Self {
        RangeGeneric::RangeFrom(value)
    }
}

impl<U: RangeItem> From<RangeFull> for RangeGeneric<U> {
    fn from(_: RangeFull) -> Self {
        RangeGeneric::RangeFull
    }
}

impl<U: RangeItem> From<RangeInclusive<U>> for RangeGeneric<U> {
    fn from(value: RangeInclusive<U>) -> Self {
        RangeGeneric::RangeInclusive(value)
    }
}

impl<U: RangeItem> From<RangeTo<U>> for RangeGeneric<U> {
    fn from(value: RangeTo<U>) -> Self {
        RangeGeneric::RangeTo(value)
    }
}

impl<U: RangeItem> From<RangeToInclusive<U>> for RangeGeneric<U> {
    fn from(value: RangeToInclusive<U>) -> Self {
        RangeGeneric::RangeToInclusive(value)
    }
}

impl<'de, U: RangeItem> Deserialize<'de> for RangeGeneric<U>
where
    U: FromStr,
    U::Err: Display,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RangeVisitor<U> {
            marker: PhantomData<U>,
        }

        impl<U: RangeItem> de::Visitor<'_> for RangeVisitor<U>
        where
            U: FromStr,
            U::Err: Display,
        {
            type Value = RangeGeneric<U>;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a range like '0..5' or '0..=5'")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                match value.find("..") {
                    Some(idx) => {
                        let start = &value[..idx];
                        let end = &value[idx + 2..];
                        if idx == 0 {
                            if end.is_empty() {
                                Ok(RangeGeneric::RangeFull)
                            } else if let Some(end) = end.strip_prefix('=') {
                                let end = U::from_str(end).map_err(|e| E::custom(e))?;
                                Ok(RangeGeneric::RangeToInclusive(..=end))
                            } else {
                                let end = U::from_str(end).map_err(|e| E::custom(e))?;
                                Ok(RangeGeneric::RangeTo(..end))
                            }
                        } else {
                            let start = U::from_str(start).map_err(|e| E::custom(e))?;
                            if end.is_empty() {
                                Ok(RangeGeneric::RangeFrom(start..))
                            } else if let Some(end) = end.strip_prefix('=') {
                                let end = U::from_str(end).map_err(|e| E::custom(e))?;
                                Ok(RangeGeneric::RangeInclusive(start..=end))
                            } else {
                                let end = U::from_str(end).map_err(|e| E::custom(e))?;
                                Ok(RangeGeneric::Range(start..end))
                            }
                        }
                    }
                    None => match value.parse::<U>() {
                        Ok(value) => Ok(RangeGeneric::RangeInclusive(value..=value)),
                        Err(_) => Err(E::invalid_value(de::Unexpected::Str(value), &self)),
                    },
                }
            }
        }
        deserializer.deserialize_str(RangeVisitor {
            marker: PhantomData,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde() {
        fn test_value<T>(input: &str, start: T, end: T)
        where
            T: FromStr + RangeItem + Display + std::fmt::Debug,
            T::Err: Display,
        {
            let range: RangeGeneric<T> = yaml_serde::from_str(input).unwrap();
            let txt = format!("{range}");
            assert!(!txt.is_empty());
            assert_eq!(start, range.start());
            assert_eq!(end, range.end());
            assert!(range.contains(&range.end()));
        }
        test_value("1..=12", 1u32, 12u32);
        test_value("1..13", 1u32, 12u32);
        test_value("..13", u32::MIN, 12u32);
        test_value("..", i16::MIN, i16::MAX);
        test_value("1..", 1, i16::MAX);
        test_value("..=13", u32::MIN, 13u32);
        test_value("1", 1u32, 1u32);

        assert_eq!(
            yaml_serde::from_str::<RangeGeneric<u32>>("1").unwrap(),
            RangeGeneric::RangeInclusive(1..=1)
        );

        let range: RangeGeneric<u16> = yaml_serde::from_str("1..=12").unwrap();
        assert_eq!(
            (range.start() + range.end()) * (range.checked_len().unwrap_or(0) / 2),
            range.iter().sum::<u16>()
        );
        assert!(!range.is_empty());
        assert!(range.contains(&12));
        assert!(!range.contains(&13));

        let err = yaml_serde::from_str::<RangeGeneric<u32>>("blah").expect_err("should fail");
        tracing::debug!("parsing error: {err}");
    }

    #[test]
    fn invalid() {
        #[allow(clippy::reversed_empty_ranges)]
        let range = RangeGeneric::from(12..=1);
        assert_eq!(12, range.start());
        assert_eq!(1, range.end());
        assert_eq!(Some(0), range.checked_len());
        assert_eq!(None, range.iter().next());
        assert!(range.is_empty());
    }

    #[test]
    fn to_rangeinclusive() {
        assert_eq!(1..=11, RangeInclusive::from(RangeGeneric::from(1..12)));
        assert_eq!(1..=11, RangeInclusive::from(RangeGeneric::from(1..=11)));
        assert_eq!(0..=11, RangeGeneric::<u32>::from(..=11).into());
        assert_eq!(0..=11, RangeGeneric::<u32>::from(..12).into());
        assert_eq!(0..=u32::MAX, RangeGeneric::<u32>::from(..).into());
        assert_eq!(0..=u32::MAX, RangeGeneric::<u32>::from(0..).into());
    }

    #[test]
    fn compare() {
        /* different range types, but identical values  */
        assert!(RangeGeneric::<u32>::from(..=11) == RangeGeneric::<u32>::from(..12));
    }
}
