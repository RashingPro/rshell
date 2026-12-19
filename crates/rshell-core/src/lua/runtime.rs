use crate::{
    error::{Error, Result},
    lua::api::build_module
};
use mlua::{
    Lua,
    LuaOptions,
    Scope,
    StdLib,
    prelude::{LuaError, LuaResult}
};
use std::path::Path;

pub struct LuaRuntime {
    lua: Lua
}

pub struct LuaDeclarations {}

impl LuaRuntime {
    pub fn new() -> Result<Self> {
        Ok(Self {
            lua: Lua::new_with(StdLib::ALL_SAFE, LuaOptions::default()).map_err(|err| {
                Error::new_with_message("failed to create Lua VM".to_owned(), err.into())
            })?
        })
    }

    pub async fn run(
        self,
        config_file_path: impl AsRef<Path>,
        declarations: &mut LuaDeclarations
    ) -> Result<()> {
        self.lua
            .scope(|scope| {
                self.prepare(scope, declarations)?;

                let chunk = self.lua.load(config_file_path.as_ref());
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

    fn prepare<'s>(
        &'s self,
        scope: &'s Scope<'s, '_>,
        declarations: &mut LuaDeclarations
    ) -> LuaResult<()> {
        self.lua
            .register_module(
                "rshell",
                build_module(&self.lua, scope, declarations).map_err(|err| {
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
