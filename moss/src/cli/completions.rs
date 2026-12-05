// SPDX-FileCopyrightText: 2026 aerynOS Developers
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use clap::{CommandFactory, Parser};
use clap_complete::{Generator, shells::{Bash, Fish, Zsh}};
use clap_complete_nushell::Nushell;
use fs_err as fs;
use moss::client::Error;

#[derive(Clone, Debug, Parser)]
#[command(about = "Generate shell completions and man pages")]
pub struct Command {
    #[arg(help = "Destination directory")]
    directory: PathBuf,
}

impl Command {
    pub fn handle(self) -> Result<(), Error> {
        let mut cmd = <super::Command as CommandFactory>::command();
        let cmd_name = env!("CARGO_PKG_NAME");
        cmd.set_bin_name(cmd_name);
        cmd.build();
        fs::create_dir_all(&self.directory)?;

        clap_mangen::generate_to(cmd.clone(), &self.directory)?;

        for generator in [&Bash as &dyn Generator, &Fish, &Zsh, &Nushell] {
            let file_name = generator.file_name(cmd_name);
            let mut file = fs::File::create(self.directory.join(file_name))?;
            generator.try_generate(&cmd, &mut file)?;
        }

        Ok(())
    }
}
