use zed_extension_api::{self as zed, settings::LspSettings};

struct Cooklang;

impl zed::Extension for Cooklang {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let settings = LspSettings::for_worktree(id.as_ref(), worktree)?;
        command(settings.binary, || worktree.which("cook"))
    }
}

zed::register_extension!(Cooklang);

fn command(
    binary: Option<zed::settings::CommandSettings>,
    find_cook: impl FnOnce() -> Option<String>,
) -> zed::Result<zed::Command> {
    let (path, args, env) = match binary {
        Some(settings) => (settings.path, settings.arguments, settings.env),
        None => (None, None, None),
    };
    let command = match path {
        Some(path) if path.trim().is_empty() => {
            return Err(
                "Set lsp.cooklang.binary.path to the cook executable or remove it to use PATH."
                    .into(),
            );
        }
        Some(path) => path,
        None => find_cook()
            .filter(|p| !p.trim().is_empty())
            .ok_or("Install CookCLI with LSP support on PATH or set lsp.cooklang.binary.path.")?,
    };
    Ok(zed::Command {
        command,
        args: args.unwrap_or_else(|| vec!["lsp".into()]),
        env: env.unwrap_or_default().into_iter().collect(),
    })
}
