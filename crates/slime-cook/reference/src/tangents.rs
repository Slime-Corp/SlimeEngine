//! The engine's tangents beside those of MikkTSpace's own code in C, which judges them, and of the crate `bevy_mikktspace`, whose place they
//! took: bit for bit.

use std::error::Error;
use std::fs;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use slime_assets::CookedMesh;
use slime_cook::tangents::corner_tangents;

use crate::drawn::Mesh;

/// How many meshes are drawn.
const DRAWN: u64 = 200_000;
/// How many times each real mesh is computed to time it: the quickest counts.
const TIMES: usize = 5;

/// What [`judge`] compared.
pub struct Judged {
    pub drawn: usize,
    pub cooked: usize,
    pub corners: usize,
    /// How long the engine's code, then the crate's, take for all the cooked meshes.
    pub times: [Duration; 2],
}

/// Compares the tangents of drawn meshes, and of the cooked ones of `folders`, with those that the C code of the folder `sources` gives,
/// which it compiles in `scratch`, and with the crate's.
///
/// # Errors
///
/// At the first mesh that differs, but from the crate's where a triangle has no surface, and if the C code cannot be compiled or run.
pub fn judge(
    sources: &Path,
    scratch: &Path,
    folders: &[PathBuf],
) -> Result<Judged, Box<dyn Error>> {
    let program = compile(sources, scratch)?;
    let mut meshes: Vec<Mesh> = (0..DRAWN).map(Mesh::drawn).collect();
    let mut names: Vec<String> = (0..DRAWN)
        .map(|seed| format!("the mesh drawn from {seed}"))
        .collect();
    let drawn = meshes.len();
    for folder in folders.iter().filter(|folder| folder.is_dir()) {
        for entry in fs::read_dir(folder)? {
            let file = entry?.path();
            if file
                .extension()
                .is_some_and(|extension| extension == "mesh")
            {
                meshes.push(cooked(&file)?);
                names.push(file.display().to_string());
            }
        }
    }
    let judged = with_c(&program, &meshes)?;
    let mut times = [Duration::ZERO; 2];
    for (index, (mesh, judged)) in meshes.iter().zip(&judged).enumerate() {
        let repeat = if index < drawn { 1 } else { TIMES };
        let (ours, our_time) = timed(repeat, || corner_tangents(mesh.surface()));
        let (theirs, their_time) = timed(repeat, || with_bevy(mesh));
        if index >= drawn {
            times[0] += our_time;
            times[1] += their_time;
        }
        for (corner, judged) in judged.iter().enumerate() {
            // What the C code leaves where it finds none.
            let ours_there = ours[corner].unwrap_or([1.0, 0.0, 0.0, -1.0]);
            if ours_there.map(bits) != judged.map(bits) {
                let name = &names[index];
                return Err(format!(
                    "{name}, corner {corner}: {ours_there:?} here, {judged:?} in C"
                )
                .into());
            }
        }
        // The crate puts the triangles without a surface last before it welds the corners, where the C code does so after: its tangents
        // may then differ.
        let same = |(ours, theirs): (&Option<[f32; 4]>, &Option<[f32; 4]>)| {
            ours.map(|tangent| tangent.map(bits)) == theirs.map(|tangent| tangent.map(bits))
        };
        if !has_flat_triangle(mesh) && !ours.iter().zip(&theirs).all(same) {
            return Err(format!("{}: bevy_mikktspace differs", names[index]).into());
        }
    }
    Ok(Judged {
        drawn,
        cooked: meshes.len() - drawn,
        corners: meshes.iter().map(|mesh| mesh.indices.len()).sum(),
        times,
    })
}

/// Whether two corners of one of the triangles are at one place.
fn has_flat_triangle(mesh: &Mesh) -> bool {
    mesh.indices.as_chunks::<3>().0.iter().any(|triangle| {
        let [a, b, c] = triangle.map(|index| mesh.positions[index as usize]);
        a == b || b == c || c == a
    })
}

/// The mesh of a cooked file.
fn cooked(file: &Path) -> Result<Mesh, Box<dyn Error>> {
    let mesh = CookedMesh::from_bytes(&fs::read(file)?)?;
    Ok(Mesh {
        positions: mesh.positions,
        normals: mesh.normals,
        uvs: mesh.uvs.iter().map(|&[u, v]| [u, 1.0 - v]).collect(),
        indices: mesh.indices,
    })
}

/// The bits of `x`, one same value for all that is not a number: which one a processor gives is not promised.
fn bits(x: f32) -> u32 {
    if x.is_nan() { u32::MAX } else { x.to_bits() }
}

/// What `compute` gives, and the least of its times.
fn timed<T>(times: usize, compute: impl Fn() -> T) -> (T, Duration) {
    let once = || {
        let start = Instant::now();
        let result = compute();
        (result, start.elapsed())
    };
    let (result, mut least) = once();
    for _ in 1..times {
        least = least.min(once().1);
    }
    (result, least)
}

/// The program of `mikktspace.c`, beside this file, with the code of the folder `sources`.
fn compile(sources: &Path, scratch: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let program = scratch.join("mikktspace");
    let compiled = Command::new("cc")
        // Each operation rounded, as the C is written.
        .args(["-O2", "-ffp-contract=off", "-I"])
        .arg(sources)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/mikktspace.c"))
        .arg(sources.join("mikktspace.c"))
        .arg("-lm")
        .arg("-o")
        .arg(&program)
        .status()
        .map_err(|error| format!("`cc`, a compiler of C, does not start: {error}"))?;
    if compiled.success() {
        Ok(program)
    } else {
        Err(format!("{} holds no MikkTSpace that compiles", sources.display()).into())
    }
}

/// The tangents that the C code gives each corner of `meshes`.
fn with_c(program: &Path, meshes: &[Mesh]) -> Result<Vec<Vec<[f32; 4]>>, Box<dyn Error>> {
    let mut child = Command::new(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = BufWriter::new(child.stdin.take().expect("piped"));
    let mut output = child.stdout.take().expect("piped");
    let mut bytes = Vec::new();
    std::thread::scope(|scope| -> std::io::Result<()> {
        // Written beside, or the two programs would wait for each other once the pipes are full.
        let writer = scope.spawn(move || -> std::io::Result<()> {
            for mesh in meshes {
                input.write_all(&(mesh.indices.len() as u32).to_ne_bytes())?;
                for &index in &mesh.indices {
                    let vertex = index as usize;
                    let numbers = (mesh.positions[vertex].iter())
                        .chain(&mesh.normals[vertex])
                        .chain(&mesh.uvs[vertex]);
                    for number in numbers {
                        input.write_all(&number.to_ne_bytes())?;
                    }
                }
            }
            input.flush()
        });
        output.read_to_end(&mut bytes)?;
        writer.join().expect("the writer does not panic")
    })?;
    let corners: usize = meshes.iter().map(|mesh| mesh.indices.len()).sum();
    if !child.wait()?.success() || bytes.len() != corners * 16 {
        return Err("the C code stopped before the last mesh".into());
    }
    let mut tangents = bytes.as_chunks::<4>().0.as_chunks::<4>().0.iter();
    Ok(meshes
        .iter()
        .map(|mesh| {
            tangents
                .by_ref()
                .take(mesh.indices.len())
                .map(|tangent| tangent.map(f32::from_ne_bytes))
                .collect()
        })
        .collect())
}

/// The tangents that the crate gives each corner of `mesh`.
fn with_bevy(mesh: &Mesh) -> Vec<Option<[f32; 4]>> {
    let mut corners = Corners {
        mesh,
        tangents: vec![None; mesh.indices.len()],
    };
    bevy_mikktspace::generate_tangents(&mut corners).expect("it has no way to fail");
    corners.tangents
}

struct Corners<'a> {
    mesh: &'a Mesh,
    tangents: Vec<Option<[f32; 4]>>,
}

impl Corners<'_> {
    fn vertex(&self, face: usize, corner: usize) -> usize {
        self.mesh.indices[face * 3 + corner] as usize
    }
}

impl bevy_mikktspace::Geometry for Corners<'_> {
    fn num_faces(&self) -> usize {
        self.mesh.indices.len() / 3
    }

    fn num_vertices_of_face(&self, _face: usize) -> usize {
        3
    }

    fn position(&self, face: usize, corner: usize) -> [f32; 3] {
        self.mesh.positions[self.vertex(face, corner)]
    }

    fn normal(&self, face: usize, corner: usize) -> [f32; 3] {
        self.mesh.normals[self.vertex(face, corner)]
    }

    fn tex_coord(&self, face: usize, corner: usize) -> [f32; 2] {
        self.mesh.uvs[self.vertex(face, corner)]
    }

    fn set_tangent(
        &mut self,
        tangent: Option<bevy_mikktspace::TangentSpace>,
        face: usize,
        corner: usize,
    ) {
        self.tangents[face * 3 + corner] = tangent.map(|tangent| tangent.tangent_encoded());
    }
}
