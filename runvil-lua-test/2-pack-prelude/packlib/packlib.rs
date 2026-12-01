//! The `packlib` Pack: no tools, only a Lua prelude of shared functions.
//!
//! Registered in runvil-cli's `main.rs` next to the MCP Plugin:
//!
//! ```text
//! .with_rust_plugin(packlib::install)
//! ```

use std::sync::Arc;

use runvil::packs::PackId;
use runvil::plugin::{Pack, PackInfo, PackRegistry, ToolContext};
use runvil::{BoxFuture, Error, ErrorCode, ToolInfo, ToolOutput, make_tool_error};

const PACKLIB: PackInfo = PackInfo::new("jason/packlib")
    .description("Shared Lua functions and snippets")
    .prelude(include_str!("prelude.lua"));

struct PackLib;

impl Pack for PackLib {
    fn tools(&self) -> Vec<ToolInfo> {
        Vec::new()
    }

    fn call<'a>(
        &'a self,
        _cx: ToolContext<'a>,
        _args: serde_json::Value,
    ) -> BoxFuture<'a, Result<ToolOutput, Error>> {
        Box::pin(async move {
            Err(make_tool_error(
                ErrorCode::ToolOther,
                "packlib offers no tools",
            ))
        })
    }
}

fn new_pack(_id: &PackId) -> Result<Arc<dyn Pack>, Error> {
    Ok(Arc::new(PackLib))
}

/// Inserts the `packlib` Pack into the Host's registry.
pub fn install(packs: &mut PackRegistry) -> Result<(), Error> {
    packs.insert(PACKLIB, new_pack)
}
