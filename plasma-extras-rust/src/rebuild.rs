//! `plasma-login-custom-rebuild`: builds and installs Plasma Login Manager with this project's
//! patch, using Arch's official build recipe, compiled for this computer's CPU.

use std::{ffi::OsString, fmt::Write as _, fs, path::Path};

use crate::{
    app::{App, say},
    cpu::Cpu,
    host::{Host, Result, Run, Stop, failed, sudo},
};

pub const COMMAND: &str = "/usr/local/bin/plasma-login-custom-rebuild";
pub(crate) const FOLDER: &str = "/usr/local/share/plasma-login-custom";
pub(crate) const PATCH: &str = "/usr/local/share/plasma-login-custom/custom-options.patch";
/// Part of the package this builds, so it's gone when a KDE update replaces that
pub(crate) const ACTIVE: &str = "/usr/share/plasma-login-custom/installed";

const RECIPE: &str =
    "https://gitlab.archlinux.org/archlinux/packaging/packages/plasma-login-manager.git";

impl<H: Host> App<'_, H> {
    /// The command itself. `args` doesn't include its name.
    pub fn start_rebuild(&mut self, args: &[String]) -> Result<bool> {
        let target = args.first().map_or("auto", String::as_str);
        let result = self.rebuild_command(target);
        self.end(result, false)
    }

    fn rebuild_command(&mut self, target: &str) -> Result<bool> {
        if self.host.is_root() {
            return failed("Run as your normal user, not with sudo.");
        }
        if target == "detect" {
            let build = self.cpu().best_build();
            say!(self, "{}", build.name);
            return Ok(true);
        }
        let target = self.rebuild(target)?;
        say!(
            self,
            "Done ({target}). Set the options in System Settings > Login Screen, then reboot to see them."
        );
        Ok(true)
    }

    pub(crate) fn cpu(&self) -> Cpu {
        let loader = "/usr/lib/ld-linux-x86-64.so.2";
        Cpu {
            info: self.host.file("/proc/cpuinfo").unwrap_or_default(),
            loader_help: self.host.output(&Run::new(loader, ["--help"])),
        }
    }

    /// `target` is the name of a build, or `auto` for the best one. Returns the one it built.
    pub(crate) fn rebuild<'a>(&mut self, target: &'a str) -> Result<&'a str> {
        let cpu = self.cpu();
        let target = match target {
            "auto" => cpu.best_build().name,
            "x86-64" | "x86-64-v2" | "x86-64-v3" | "x86-64-v4" | "znver4" => target,
            _ => {
                return failed(format!(
                    "Unknown CPU target '{target}'. Use auto, x86-64, x86-64-v2, x86-64-v3, x86-64-v4 or znver4."
                ));
            }
        };
        if !cpu.can_run(target) {
            return failed(format!(
                "This CPU can't run code built for {target}, so the login screen would crash. Not building."
            ));
        }
        self.step(&sudo(["pacman", "-S", "--needed", "base-devel", "git"]))?;
        say!(self, "Your CPU: {}", cpu.name());
        say!(self, "Building for: {target}");

        // Deleted when this ends, whatever happens
        let temp = self.host.temp_folder()?;
        let folder = temp.path().join("plasma-login-manager");
        self.step(&Run::new("git", ["clone", "--depth", "1", RECIPE]).arg(&folder))?;
        let patch = folder.join("custom-options.patch");
        self.step(&Run::new("cp", [PATCH]).arg(&patch))?;
        // KDE's release signing keys: makepkg checks the source's signature with them
        let keys = signing_keys(&folder)?;
        self.step(&Run::new("gpg", ["--quiet", "--import"]).args(keys))?;

        let info = self
            .host
            .output(&Run::new("pacman", ["-Si", "plasma-login-manager"]));
        let checksum = self.host.output(&Run::new("sha256sum", [&patch]));
        let recipe_file = folder.join("PKGBUILD");
        let recipe = fs::read_to_string(&recipe_file).unwrap_or_default();
        let Some(recipe) = with_patch(
            &recipe,
            target,
            release(&info).unwrap_or("1"),
            checksum.split_whitespace().next().unwrap_or_default(),
        ) else {
            return failed("Arch's build recipe has changed shape; not building.");
        };
        fs::write(&recipe_file, recipe).map_err(Stop::at(&recipe_file))?;

        let mut build = Run::new("makepkg", ["-si"]);
        build.dir = Some(folder);
        self.step(&build)?;
        Ok(target)
    }
}

fn signing_keys(folder: &Path) -> Result<Vec<OsString>> {
    let files = fs::read_dir(folder.join("keys/pgp")).into_iter().flatten();
    let keys: Vec<_> = files
        .filter_map(|file| Some(file.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "asc"))
        .map(Into::into)
        .collect();
    // Without any, gpg would wait for one to be typed in
    if keys.is_empty() {
        return failed("Arch's build recipe has no signing keys; not building.");
    }
    Ok(keys)
}

/// The number after the last `-` in `Version : 6.8.4-1.1`, without its fraction. With several
/// repositories, pacman uses the first.
fn release(info: &str) -> Option<&str> {
    let version = info.lines().find(|line| line.starts_with("Version"))?;
    let (_, release) = version.rsplit_once('-')?;
    let end = release
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(release.len());
    Some(&release[..end]).filter(|number| !number.is_empty())
}

/// Arch's recipe with the patch and compiler options added. `None` if it isn't built the way
/// this expects.
fn with_patch(recipe: &str, target: &str, release: &str, checksum: &str) -> Option<String> {
    // Renames Arch's steps, so the ones added below can run them
    let mut found = Vec::new();
    let mut out = String::new();
    for line in recipe.lines() {
        let step = ["prepare", "build", "package"]
            .into_iter()
            .find_map(|step| {
                let rest = line.strip_prefix(step)?.strip_prefix("()")?;
                Some((step, rest.trim_start_matches(' ').strip_prefix('{')?))
            });
        if let Some((step, rest)) = step {
            found.push(step);
            let _ = writeln!(out, "_arch_{step}() {{{rest}");
        } else {
            out += line;
            out.push('\n');
        }
    }
    if !found.contains(&"build") || !found.contains(&"package") {
        return None;
    }
    // Release number just above the repo's, so pacman keeps this build until a newer version,
    // with any security fixes, comes out and replaces it.
    let _ = write!(
        out,
        r#"
# --- plasma-login-custom additions ---
pkgrel={release}.99
pkgdesc+=" (custom options, built for {target})"
source+=(custom-options.patch)
sha256sums+=({checksum})
options+=(!debug)
declare -F _arch_prepare >/dev/null || _arch_prepare() {{ :; }}
prepare() {{
  _arch_prepare
  patch -d "$srcdir/$pkgname-$pkgver" -Np1 -i "$srcdir/custom-options.patch"
}}
build() {{
  # The compiler uses the last -march/-mtune it's given, so these override the system's.
  # -mtune only orders the code to suit this CPU, so other CPUs can still run it.
  CFLAGS+=" -march={target} -mtune=native"
  CXXFLAGS+=" -march={target} -mtune=native"
  _arch_build
}}
package() {{
  _arch_package
  install -d "$pkgdir/usr/share/plasma-login-custom"
  echo {target} > "$pkgdir/usr/share/plasma-login-custom/installed"
}}
"#
    );
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_release_number() {
        let info = "Repository : cachyos\nVersion         : 6.8.4-3.1\n\nVersion : 6.8.4-1\n";
        assert_eq!(release(info), Some("3"));
        assert_eq!(release("Version : 1:6.8.4-12\n"), Some("12"));
        assert_eq!(release(""), None);
        assert_eq!(release("Version : 6.8.4-x\n"), None);
    }

    #[test]
    fn wraps_arch_steps() {
        let recipe =
            "pkgrel=1\nprepare() {\n  a\n}\nbuild()  {\n  build() {\n}\npackage() { b; }\n";
        let patched = with_patch(recipe, "x86-64-v3", "2", "abc").unwrap();
        assert!(patched.starts_with(
            "pkgrel=1\n_arch_prepare() {\n  a\n}\n_arch_build() {\n  build() {\n}\n_arch_package() { b; }\n"
        ));
        for line in [
            "pkgrel=2.99",
            "sha256sums+=(abc)",
            "  CFLAGS+=\" -march=x86-64-v3 -mtune=native\"",
            "  patch -d \"$srcdir/$pkgname-$pkgver\" -Np1 -i \"$srcdir/custom-options.patch\"",
        ] {
            assert!(patched.lines().any(|found| found == line), "{line}");
        }
    }

    #[test]
    fn refuses_a_recipe_it_does_not_know() {
        assert_eq!(with_patch("build() {\n}\n", "x86-64", "1", ""), None);
        assert_eq!(
            with_patch("function build {\n}\npackage() {\n}\n", "x86-64", "1", ""),
            None
        );
    }
}
