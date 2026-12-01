// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) ysuga

//! `juiz_opm`: the one command of the tools (see [`juiz_opm::cli`]).

fn main() -> std::process::ExitCode {
    juiz_opm::cli::run("juiz_opm", std::env::args().skip(1).collect())
}
