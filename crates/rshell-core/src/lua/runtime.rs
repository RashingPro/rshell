use crate::lua::{
    api::build_module,
    error::{Error, Result}
};
use mlua::{
    Lua,
    LuaOptions,
    Scope,
    StdLib,
    prelude::{LuaError, LuaResult}
};
use std::path::PathBuf;

pub struct LuaRuntime {
    lua: Lua,
    config_file_path: PathBuf
}

impl LuaRuntime {
    pub fn new(config_file_path: PathBuf) -> Result<Self> {
        Ok(Self {
            lua: Lua::new_with(StdLib::ALL_SAFE, LuaOptions::default()).map_err(|err| {
                Error::new_with_message("failed to create Lua VM".to_owned(), err.into())
            })?,
            config_file_path
        })
    }

    pub async fn run(self) -> Result<()> {
        self.lua
            .scope(|scope| {
                self.prepare(scope)?;

                let chunk = self.lua.load(&*self.config_file_path);
                chunk.exec()?;

                Ok(())
            })
            .map_err(|err| {
                if let Some(err) = err.downcast_ref::<Error>() {
                    err.clone()
                } else {
                    err.into()
                }
            })?;

        Ok(())
    }

    fn prepare<'s>(&'s self, scope: &'s Scope<'s, '_>) -> LuaResult<()> {
        self.lua
            .register_module(
                "rshell",
                build_module(&self.lua, scope).map_err(|err| {
                    LuaError::external(Error::new_with_message(
                        "failed to build RShell module".to_owned(),
                        err.into()
                    ))
                })?
            )
            .map_err(|err| {
                LuaError::external(Error::new_with_message(
                    "failed to register RShell module".to_owned(),
                    err.into()
                ))
            })?;

        Ok(())
    }
}
