//! What the CPU is, and which build of the login screen suits it.

#[derive(Debug)]
pub struct Build {
    /// As compilers and Arch call it
    pub name: &'static str,
    /// The CPUs it's for
    pub cpus: &'static str,
}

const fn build(name: &'static str, cpus: &'static str) -> Build {
    Build { name, cpus }
}

/// The best first
static BUILDS: [Build; 4] = [
    build("znver4", "AMD Zen 4 and newer"),
    build("x86-64-v4", "CPUs with AVX-512"),
    build("x86-64-v3", "CPUs with AVX2"),
    build("x86-64-v2", "CPUs with SSE4.2"),
];
static ANY: Build = build("x86-64", "any 64-bit Intel or AMD CPU");

/// What the computer says about its CPU
pub struct Cpu {
    /// /proc/cpuinfo
    pub info: String,
    /// What glibc's own loader says it supports
    pub loader_help: String,
}

impl Cpu {
    pub fn name(&self) -> &str {
        self.field("model name").unwrap_or("unknown")
    }

    /// The most optimized build this CPU can run
    pub fn best_build(&self) -> &'static Build {
        BUILDS
            .iter()
            .find(|build| self.can_run(build.name))
            .unwrap_or(&ANY)
    }

    /// A build it can't run would crash the login screen at startup
    pub fn can_run(&self, build: &str) -> bool {
        match build {
            "x86-64" => true,
            "znver4" => self.is_zen4(),
            _ => self.loader_help.lines().any(|line| {
                line.trim_start()
                    .strip_prefix(build)
                    .is_some_and(|rest| rest.starts_with(" (supported"))
            }),
        }
    }

    fn is_zen4(&self) -> bool {
        let flags = self.field("flags").unwrap_or_default();
        let has = |flag| flags.split(' ').any(|have| have == flag);
        let family = self
            .field("cpu family")
            .and_then(|family| family.parse().ok());
        // AMD family 25 also includes Zen 3, which doesn't have AVX-512
        self.field("vendor_id") == Some("AuthenticAMD")
            && family.is_some_and(|family: u32| family >= 25)
            && has("avx512_bf16")
            && has("avx512_vpopcntdq")
    }

    /// The first one, since every core has its own
    fn field(&self, name: &str) -> Option<&str> {
        self.info.lines().find_map(|line| {
            let (found, value) = line.split_once(':')?;
            (found.trim_end() == name).then(|| value.trim())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cpu(info: &str, loader_help: &str) -> Cpu {
        Cpu {
            info: info.into(),
            loader_help: loader_help.into(),
        }
    }

    #[test]
    fn reads_the_name() {
        let info = "processor\t: 0\nmodel\t\t: 97\nmodel name\t: AMD Ryzen 7\nflags\t\t: fpu\n\nmodel name\t: Second\n";
        assert_eq!(cpu(info, "").name(), "AMD Ryzen 7");
        assert_eq!(cpu("processor : 0\nBogoMIPS : 50\n", "").name(), "unknown");
    }

    #[test]
    fn only_zen_4_and_newer_run_znver4() {
        let zen4 = |vendor: &str, family: u32, flags: &str| {
            let info = format!(
                "processor\t: 0\nvendor_id\t: {vendor}\ncpu family\t: {family}\nmodel\t\t: 97\nflags\t\t: fpu {flags}\n\n"
            );
            cpu(&info, "").best_build().name == "znver4"
        };
        let avx512 = "avx512_bf16 avx512_vpopcntdq";
        assert!(zen4("AuthenticAMD", 25, avx512) && zen4("AuthenticAMD", 26, avx512));
        assert!(!zen4("AuthenticAMD", 25, "avx2"), "Zen 3");
        assert!(!zen4("AuthenticAMD", 23, avx512) && !zen4("GenuineIntel", 25, avx512));
    }

    #[test]
    fn asks_the_loader_about_the_others() {
        let help = "Subdirectories of glibc-hwcaps directories, in priority order:\n  x86-64-v4 (masked)\n  \
                    x86-64-v3 (supported, searched)\n  x86-64-v2 (supported, searched)\n";
        let pc = cpu("", help);
        assert!(!pc.can_run("x86-64-v4") && pc.can_run("x86-64-v3") && pc.can_run("x86-64-v2"));
        assert_eq!(pc.best_build().name, "x86-64-v3");
        assert_eq!(cpu("", "").best_build().name, "x86-64");
    }
}
