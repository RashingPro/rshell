use crate::lua::runtime::LuaDeclarations;
use mlua::{IntoLua, Lua, Scope, prelude::LuaResult};

pub fn build_module<'s>(
    lua: &Lua,
    scope: &'s Scope<'s, '_>,
    declarations: &mut LuaDeclarations
) -> LuaResult<impl IntoLua> {
    let rshell = lua.create_table()?;

    Ok(rshell)
}
