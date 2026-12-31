//! Compiles shaders into the packages that the repository keeps: for each `NAME.wgsl` given,
//! `compiled/NAME.vulkan` and `compiled/NAME.direct3d12` beside it. `scripts/shaders.sh` runs it on
//! every shader of the engine, with the versions of its tools that the Nix shell pins.
//!
//! ```text
//! slime-shader-compiler [--check] FILE.wgsl...
//! ```
//!
//! With `--check`, it writes nothing, and fails if a package is not what it makes. It needs `dxc`,
//! and `spirv-val`, Khronos's validator, by which it has every SPIR-V module checked.

use std::error::Error;
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::{env, fs};

use slime_shader::{Code, ShaderPackage};
use slime_shader_compiler::{Dxc, Shader};

fn main() -> ExitCode {
    let mut arguments: Vec<_> = env::args_os().skip(1).collect();
    let given = arguments.len();
    arguments.retain(|argument| argument != "--check");
    let check = arguments.len() < given;
    if arguments.is_empty() {
        eprintln!("usage: slime-shader-compiler [--check] FILE.wgsl...");
        return ExitCode::from(2);
    }
    let dxc = Dxc::new("dxc");
    let mut failed = false;
    for source in arguments.iter().map(Path::new) {
        match compile(source, &dxc, check) {
            Ok(()) => println!("{}", source.display()),
            Err(error) => {
                eprintln!("{}: {error}", source.display());
                failed = true;
            }
        }
    }
    ExitCode::from(u8::from(failed))
}

/// Writes the packages of the shader in the file `source`, or, with `check`, compares them with
/// those written.
fn compile(source: &Path, dxc: &Dxc, check: bool) -> Result<(), Box<dyn Error>> {
    let wgsl = fs::read_to_string(source)?;
    let shader = Shader::read(&wgsl)?;
    let vulkan = shader.for_vulkan()?;
    validate(&vulkan)?;
    let direct3d12 = shader.for_direct3d12(dxc)?;
    for (package, system) in [(vulkan, "vulkan"), (direct3d12, "direct3d12")] {
        let path = package_path(source, system)?;
        let bytes = package.to_bytes();
        if !check {
            if let Some(directory) = path.parent() {
                fs::create_dir_all(directory)?;
            }
            fs::write(&path, bytes)?;
        } else if fs::read(&path).ok().as_ref() != Some(&bytes) {
            return Err(format!(
                "{} is not what its source makes: run scripts/shaders.sh",
                path.display()
            )
            .into());
        }
    }
    Ok(())
}

/// The file of the package of `source` for `system`.
fn package_path(source: &Path, system: &str) -> Result<PathBuf, Box<dyn Error>> {
    if source.extension() != Some(OsStr::new("wgsl")) {
        return Err("not a file of WGSL, whose name ends in .wgsl".into());
    }
    let name = source.file_name().ok_or("no file's name")?;
    Ok(source
        .with_file_name("compiled")
        .join(name)
        .with_extension(system))
}

/// Has Khronos's validator check each SPIR-V module of `package`, as Vulkan 1.3 reads it.
fn validate(package: &ShaderPackage) -> Result<(), Box<dyn Error>> {
    let Code::SpirV(modules) = &package.code else {
        return Err("no SPIR-V to check".into());
    };
    for (entry_point, module) in package.entry_points.iter().zip(modules) {
        let mut validator = Command::new("spirv-val")
            .args(["--target-env", "vulkan1.3", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("spirv-val cannot be run: {error}"))?;
        let bytes: Vec<u8> = module.iter().flat_map(|word| word.to_le_bytes()).collect();
        // It reads the whole module before it says a word, and the pipe closes at the end of this
        // statement.
        validator
            .stdin
            .take()
            .ok_or("spirv-val takes no input")?
            .write_all(&bytes)?;
        let output = validator.wait_with_output()?;
        if !output.status.success() {
            return Err(format!(
                "Khronos's validator refuses the SPIR-V of {entry_point}: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
    }
    Ok(())
}
