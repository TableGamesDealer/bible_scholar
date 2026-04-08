use super::*;
#[derive(Parser, Debug)]
/// Arguments for the workspace command
pub struct WorkspaceArgs {}
pub async fn run_workspace(workspace_args: WorkspaceArgs) -> Result<()> {
    let _ = workspace_args;
    Ok(())
}
