#!/usr/bin/env nu
# Regenerates the legendary-theme effects (src/shaders/th_*.rs, src/th_groups.rs, the registration in src/shaders.rs,
# tools/kernels and scripts/gen-kernels.nu) with agsl2rs, the AGSL to Rust translator
# (https://github.com/FusumaLabs/agsl2rs). Needs a checkout of it (AGSL2RS_DIR, default ~/Projects/agsl2rs) and the
# app's AGSL directory (AGSL_ROOT, see agsl2rs). After it: `just kernels` and `just check-all`.

# The agsl2rs checkout.
export def agsl2rs-dir [] {
    $env.AGSL2RS_DIR? | default ($env.HOME | path join Projects agsl2rs)
}

# The agsl2rs script that does the work.
export def script [] {
    agsl2rs-dir | path join scripts agsl2rs.nu
}

def main [] {
    let root = ($env.FILE_PWD | path dirname)
    if not ((script) | path exists) {
        error make --unspanned {msg: $"no agsl2rs checkout at (agsl2rs-dir): git clone https://github.com/FusumaLabs/agsl2rs, or set AGSL2RS_DIR"}
    }
    with-env {PIXSHADE_DIR: $root} { ^nu (script) themes }
}
