//! What `use exact_game::*` gave the pure rules, and the stand-in that replaces it.
//!
//! The real engine (not linked here) provides an ECS (`World`, `Entity`,
//! `Resource`), a renderer, audio, asset import, and a deterministic serializer.
//! The integer rules only touch four of those:
//!
//! | Engine item | Used for | Replacement |
//! |---|---|---|
//! | `#[derive(Data)]` + `#[data(skip)]` | `bin::to_vec` byte compare of battles; the path cache is skipped | this crate's `Data` derive, writing little-endian fields in declaration order |
//! | `bin::to_vec` | `path_cache` / `drop_strip` tests | `bin::to_vec` below |
//! | `#[derive(Resource)]` | marker on `Town` so the engine can store it; no rule reads it | empty derive |
//! | `math::{sin, cos, atan2}` | drawing only (`roost` facing). Combat uses integer `battle::sin_milli` | `f32` methods |
//! | `asset::{Model, MeshData, MaterialData, Node, AlphaMode}` | `paint::model`, the hinged-card mesh. Not a rule | plain structs in `asset` |
//!
//! `World`, input, cameras, audio, and `Game::tick` are not replaced. HUD
//! commands that call into the rules live in `village/logic/src/lib.rs::command`
//! and `edit.rs`; see `village-2d/REPORT.md`.

pub use exact_game_derive::{Data, Resource};

/// Byte encoding of a `Data` value. Same process, same bytes: the tests only
/// compare two values encoded with this, they do not store the bytes.
pub trait Bin {
    fn bin_write(&self, out: &mut Vec<u8>);
}

pub mod bin {
    use super::Bin;

    pub fn to_vec<T: Bin + ?Sized>(value: &T) -> Vec<u8> {
        let mut out = Vec::new();
        value.bin_write(&mut out);
        out
    }
}

pub mod math {
    pub fn sin(x: f32) -> f32 {
        x.sin()
    }
    pub fn cos(x: f32) -> f32 {
        x.cos()
    }
    /// `atan2(y, x)`, matching `f32::atan2` argument order.
    pub fn atan2(y: f32, x: f32) -> f32 {
        y.atan2(x)
    }
}

pub mod asset {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum AlphaMode {
        #[default]
        Opaque,
        Mask,
        Blend,
    }

    #[derive(Clone, Debug, Default)]
    pub struct MeshData {
        pub positions: Vec<f32>,
        pub normals: Vec<f32>,
        pub uvs: Vec<f32>,
        pub indices: Vec<u32>,
        pub bounds: [f32; 6],
    }

    #[derive(Clone, Debug, Default)]
    pub struct MaterialData {
        pub name: String,
        pub base_color: [f32; 4],
        pub base_color_texture: Option<u32>,
        pub metallic: f32,
        pub alpha_mode: AlphaMode,
        pub double_sided: bool,
        pub unlit: bool,
    }

    #[derive(Clone, Debug, Default)]
    pub struct Node {
        pub mesh: Option<u32>,
    }

    #[derive(Clone, Debug, Default)]
    pub struct Model {
        pub bounds: [f32; 6],
        pub meshes: Vec<MeshData>,
        pub materials: Vec<MaterialData>,
        pub textures: Vec<String>,
        pub nodes: Vec<Node>,
    }
}

macro_rules! bin_int {
    ($($t:ty),*) => {$(
        impl Bin for $t {
            fn bin_write(&self, out: &mut Vec<u8>) {
                out.extend_from_slice(&self.to_le_bytes());
            }
        }
    )*};
}

bin_int!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, usize, isize, f32, f64);

impl Bin for bool {
    fn bin_write(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self));
    }
}

impl Bin for String {
    fn bin_write(&self, out: &mut Vec<u8>) {
        self.as_str().bin_write(out);
    }
}

impl Bin for str {
    fn bin_write(&self, out: &mut Vec<u8>) {
        let bytes = self.as_bytes();
        (bytes.len() as u32).bin_write(out);
        out.extend_from_slice(bytes);
    }
}

impl<T: Bin> Bin for Vec<T> {
    fn bin_write(&self, out: &mut Vec<u8>) {
        (self.len() as u32).bin_write(out);
        for item in self {
            item.bin_write(out);
        }
    }
}

impl<T: Bin> Bin for Option<T> {
    fn bin_write(&self, out: &mut Vec<u8>) {
        match self {
            None => out.push(0),
            Some(v) => {
                out.push(1);
                v.bin_write(out);
            }
        }
    }
}

impl<T: Bin, const N: usize> Bin for [T; N] {
    fn bin_write(&self, out: &mut Vec<u8>) {
        for item in self {
            item.bin_write(out);
        }
    }
}

macro_rules! bin_tuple {
    ($($n:ident),*) => {
        impl<$($n: Bin),*> Bin for ($($n,)*) {
            fn bin_write(&self, out: &mut Vec<u8>) {
                #[allow(non_snake_case)]
                let ($($n,)*) = self;
                $($n.bin_write(out);)*
            }
        }
    };
}

bin_tuple!(A, B);
bin_tuple!(A, B, C);
bin_tuple!(A, B, C, D);
bin_tuple!(A, B, C, D, E);
