//! The `strlib_pack` Pack: no tools, only a Lua prelude read from disk when
//! the Host starts, so editing the Lua needs no rebuild.
//!
//! Registered in runvil-cli's `main.rs` next to the MCP Plugin:
//!
//! ```text
//! .with_rust_plugin(move |packs| strlib::install(packs, &prelude_path))
//! ```

use std::fs;
use std::path::Path;
use std::sync::Arc;

use runvil::packs::PackId;
use runvil::plugin::{Pack, PackInfo, PackRegistry, ToolContext};
use runvil::{BoxFuture, Error, ErrorCode, ToolInfo, ToolOutput, make_tool_error};

const FQN: &str = "jason/strlib_pack";
const DESCRIPTION: &str = "Shared string functions and prose";

struct StrLib;

impl Pack for StrLib {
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
                "strlib_pack offers no tools",
            ))
        })
    }
}

fn new_pack(_id: &PackId) -> Result<Arc<dyn Pack>, Error> {
    Ok(Arc::new(StrLib))
}

/// Inserts the `strlib_pack` Pack with the Lua at `prelude_path` as its prelude.
///
/// A prelude file that cannot be read leaves the Pack unavailable, so a
/// prompt declaring `uses: [strlib_pack]` is refused with the read error.
pub fn install(packs: &mut PackRegistry, prelude_path: &Path) -> Result<(), Error> {
    let info = PackInfo::new(FQN).description(DESCRIPTION);
    match fs::read_to_string(prelude_path) {
        Ok(prelude) => packs.insert(info.prelude(String::leak(prelude)), new_pack),
        Err(err) => {
            let message = format!("read {}: {err}", prelude_path.display());
            let reason = Error::new(ErrorCode::PluginLoadFailed, message.clone(), message);
            packs.insert_unavailable(info, reason)
        }
    }
}
