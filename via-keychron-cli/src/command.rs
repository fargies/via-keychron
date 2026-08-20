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

use std::collections::HashMap;

use anyhow::Result;
use clap::{ArgMatches, Command};
use hidapi::HidApi;

pub trait CommandTrait: Send + Sync {
    fn name(&self) -> &'static str;

    fn command(&self) -> Command;

    fn execute(&self, hid: &HidApi, args: &ArgMatches) -> Result<()>;

    fn register(&self, command: Command) -> Command {
        command.subcommand(self.command())
    }

    fn dispatch(&self, hid: &HidApi, cmd: &str, args: &ArgMatches) -> Result<bool> {
        if cmd == self.name() {
            self.execute(hid, args).and(Ok(true))
        } else {
            Ok(false)
        }
    }
}

pub trait BoxedCommandTrait {
    fn boxed() -> Box<dyn CommandTrait>;
}

impl<T> BoxedCommandTrait for T where T: Default + CommandTrait + 'static {
    fn boxed() -> Box<dyn CommandTrait> {
        Box::new(Self::default())
    }
}

pub struct CommandRegistry {
    /// Commands database
    ///
    /// Order is important for coherent "help" implementation
    db: Vec<Box<dyn CommandTrait>>,
    /// Quick reference
    map: HashMap<String, usize>,
}

impl CommandRegistry {
    /// register commands from the registry
    pub fn register(&self, command: Command) -> Command {
        command.subcommands(self.db.iter().map(|cmd| cmd.command()))
    }

    /// execute matching command
    ///
    /// returns `Ok(false)` if no such command exist in the registry
    pub fn dispatch(&self, hid: &HidApi, cmd: &str, args: &ArgMatches) -> Result<bool> {
        match self.map.get(cmd) {
            Some(&index) => self.db[index].execute(hid, args).and(Ok(true)),
            None => Ok(false),
        }
    }

    /// get command from registry
    pub fn get<'a>(&'a self, cmd: &str) -> Option<&'a dyn CommandTrait> {
        self.map.get(cmd).and_then(|&index| self.db.get(index).map(|v| v.as_ref()))
    }

    /// iterate the registry
    pub fn iter(&self) -> impl Iterator<Item = &Box<dyn CommandTrait>> {
        self.db.iter()
    }
}

impl<T> From<T> for CommandRegistry
where
    Vec<Box<dyn CommandTrait>>: From<T>,
{
    fn from(value: T) -> Self {
        let db: Vec<Box<dyn CommandTrait>> = value.into();
        CommandRegistry {
            map: HashMap::from_iter(
                db.iter()
                    .enumerate()
                    .map(|(index, cmd)| (cmd.name().to_string(), index)),
            ),
            db,
        }
    }
}
