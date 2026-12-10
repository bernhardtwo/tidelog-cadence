use std::sync::Arc;

use cadence_profile::Profile;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::schemars::JsonSchema;
use rmcp::{ServerHandler, tool, tool_handler, tool_router};
use serde::Deserialize;
use serde_json::Value;

use crate::tools::Tools;

const INSTRUCTIONS: &str = "Reads and changes the routines of Tidelog Cadence, a local day planner. \
A routine is a list of blocks for some weekdays, written in the open tidelog-routine format \
(version 1). Saving a routine replaces the template of the weekdays it names.";

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct CreateRoutine {
    #[schemars(
        description = "One routine object of the tidelog-routine format: id, name, days (mon to sun) and blocks; each block has name, category (work, meal, rest, personal), placement (fixed, flexible, soft), start (HH:MM, needed for fixed and soft) and minutes, or a pomodoro with focusMinutes, breakMinutes and count."
    )]
    pub routine: Value,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ImportRoutine {
    #[schemars(description = "A whole tidelog-routine file as JSON text.")]
    pub content: Option<String>,
    #[schemars(description = "Path of a tidelog-routine file on this computer.")]
    pub path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ExportRoutine {
    #[schemars(
        description = "Id of the routine to export, as list_routines shows it. Leave it out to export every routine."
    )]
    pub id: Option<String>,
    #[schemars(description = "Path to write the file to. Leave it out to get the JSON back.")]
    pub path: Option<String>,
}

#[derive(Clone)]
pub struct CadenceServer {
    tools: Arc<Tools>,
    tool_router: ToolRouter<Self>,
}

impl CadenceServer {
    #[must_use]
    pub fn new(profile: Profile) -> Self {
        Self {
            tools: Arc::new(Tools::new(profile)),
            tool_router: Self::tool_router(),
        }
    }
}

#[tool_router]
impl CadenceServer {
    #[tool(
        description = "List the routines in Cadence: id, name, weekdays and a short line per block."
    )]
    fn list_routines(&self) -> Result<String, String> {
        self.tools
            .list_routines()
            .map_err(|error| error.to_string())
    }

    #[tool(
        description = "Create a routine, or replace the one with the same id, and apply it to the weekdays it names. The routine is checked first; an invalid one changes nothing."
    )]
    fn create_routine(
        &self,
        Parameters(input): Parameters<CreateRoutine>,
    ) -> Result<String, String> {
        self.tools
            .create_routine(input.routine)
            .map_err(|error| error.to_string())
    }

    #[tool(
        description = "Import a whole tidelog-routine file, given as text or as a path. Every routine in it is checked first; an invalid file changes nothing."
    )]
    fn import_routine(
        &self,
        Parameters(input): Parameters<ImportRoutine>,
    ) -> Result<String, String> {
        self.tools
            .import_routine(input.content, input.path)
            .map_err(|error| error.to_string())
    }

    #[tool(
        description = "Export one routine or all of them as a tidelog-routine file, returned as JSON or written to a path."
    )]
    fn export_routine(
        &self,
        Parameters(input): Parameters<ExportRoutine>,
    ) -> Result<String, String> {
        self.tools
            .export_routine(input.id, input.path)
            .map_err(|error| error.to_string())
    }
}

#[allow(
    clippy::unused_async_trait_impl,
    reason = "rmcp's tool_handler macro writes the async trait methods"
)]
#[tool_handler(router = self.tool_router)]
impl ServerHandler for CadenceServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "cadence-mcp",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(INSTRUCTIONS)
    }
}
