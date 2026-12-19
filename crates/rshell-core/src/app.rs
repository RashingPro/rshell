use crate::{
    error::Result,
    lua::runtime::{LuaDeclarations, LuaRuntime}
};
use std::path::Path;
use tokio::runtime::Builder;

pub struct App {
    lua: LuaRuntime
}

impl App {
    pub fn new() -> Result<Self> {
        Ok(Self {
            lua: LuaRuntime::new()?
        })
    }

    pub fn run(self, config_file_path: impl AsRef<Path>) -> Result<()> {
        let rt = Builder::new_current_thread().build().unwrap();

        rt.block_on(async {
            let mut declarations = LuaDeclarations {};
            self.lua.run(config_file_path, &mut declarations).await?;

            Ok(())
        })
    }
}
