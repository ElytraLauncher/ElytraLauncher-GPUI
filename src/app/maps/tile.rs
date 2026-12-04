use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct TileKey {
    pub rx: i32,
    pub rz: i32,
    /// 世界瓦片降采样级别（0=512px，1=256px，2=128px）；种子瓦片固定 0。
    pub lod: u8,
}

impl TileKey {
    pub(crate) fn lod_for_scale(scale: f32) -> u8 {
        let size = TILE_BLOCKS * scale;
        if size >= TILE_BLOCKS {
            return 0;
        }
        let raw = (TILE_BLOCKS / size.max(1.0)).log2().floor() as i32;
        raw.clamp(0, 2) as u8
    }
}

/// 瓦片来源：决定后台线程如何渲染。
#[derive(Clone)]
pub(crate) enum TileSource {
    World {
        root: PathBuf,
        dimension: String,
        max_y: i32,
        mod_colors: bool,
        seed: Option<i64>,
    },
    Seed {
        family: String,
        seed: i64,
    },
}

pub(crate) struct TileRequest {
    pub(crate) generation: u64,
    pub(crate) key: TileKey,
    pub(crate) source: TileSource,
}

pub(crate) struct MapStructure {
    pub kind: String,
    pub x: i32,
    pub z: i32,
}

pub(crate) struct MapTile {
    pub image: Arc<RenderImage>,
    /// 史莱姆区块（区块坐标）。
    pub slime: Vec<(i32, i32)>,
    /// 种子预览的结构候选（方块坐标）；存档地图为空。
    pub structures: Vec<MapStructure>,
}

pub(crate) struct TileOutcome {
    pub(crate) generation: u64,
    pub(crate) key: TileKey,
    pub(crate) tile: Option<MapTile>,
}

/// 画布叠加层开关。
#[derive(Clone, Copy, Default)]
pub(crate) struct MapPaintOverlay {
    pub grid: bool,
    pub chunk_borders: bool,
    pub slime: bool,
}

fn decode_png(png: &[u8]) -> Option<Arc<RenderImage>> {
    let image = image::load_from_memory(png).ok()?.to_rgba8();
    let (width, height) = image.dimensions();
    rgba_to_render_image(width, height, image.into_raw())
}

fn render_world_tile(
    root: &Path,
    dimension: &str,
    max_y: i32,
    mod_colors: bool,
    seed: Option<i64>,
    key: TileKey,
) -> Option<MapTile> {
    use elytra_map::mod_color::overlay_for_world;
    use elytra_map::region_io::dimension_dir;
    use elytra_map::render::{RenderStyle, render_region_tile_lod};
    use elytra_map::tile_cache::{read_cached_tile, tile_cache_key, write_tile};

    let cache_style = format!(
        "topdown{max_y}|mod{}|lod{}",
        if mod_colors { 1 } else { 0 },
        key.lod
    );
    let cache_path = tile_cache_key(root, dimension, key.rx, key.rz, &cache_style)?;
    let png = match read_cached_tile(&cache_path) {
        Some(png) => png,
        None => {
            let region_file = dimension_dir(root, dimension)
                .join("region")
                .join(format!("r.{}.{}.mca", key.rx, key.rz));
            let overlay = mod_colors.then(|| overlay_for_world(root)).flatten();
            let png = render_region_tile_lod(
                &region_file,
                RenderStyle::TopDown {
                    max_y: max_y.clamp(-512, 512) as isize,
                },
                overlay.as_deref(),
                1usize << key.lod,
            )
            .ok()?;
            let _ = write_tile(&cache_path, &png);
            png
        }
    };
    let image = decode_png(&png)?;
    let slime = seed
        .map(|seed| {
            elytra_seedmap::slime_chunks_seed(seed, key.rx, key.rz)
                .into_iter()
                .map(|chunk| (chunk.x, chunk.z))
                .collect()
        })
        .unwrap_or_default();
    Some(MapTile {
        image,
        slime,
        structures: Vec::new(),
    })
}

fn render_seed_tile(family: &str, seed: i64, key: TileKey) -> Option<MapTile> {
    use elytra_seedmap::{
        collect_structures, read_tile, render_tile, slime_chunks, tile_cache_path, write_tile_png,
    };

    let cache_path = tile_cache_path(family, seed, key.rx, key.rz);
    let png = match read_tile(&cache_path) {
        Some(png) => png,
        None => {
            let png = render_tile(family, seed, key.rx, key.rz).ok()?;
            let _ = write_tile_png(&cache_path, &png);
            png
        }
    };
    let image = decode_png(&png)?;
    let slime = slime_chunks(family, seed, key.rx, key.rz)
        .unwrap_or_default()
        .into_iter()
        .map(|chunk| (chunk.x, chunk.z))
        .collect();
    let structures = collect_structures(family, seed, key.rx, key.rz)
        .unwrap_or_default()
        .into_iter()
        .map(|structure| MapStructure {
            kind: structure.kind,
            x: structure.x,
            z: structure.z,
        })
        .collect();
    Some(MapTile {
        image,
        slime,
        structures,
    })
}

pub(crate) fn render_tile(job: &TileRequest) -> Option<MapTile> {
    match &job.source {
        TileSource::World {
            root,
            dimension,
            max_y,
            mod_colors,
            seed,
        } => render_world_tile(root, dimension, *max_y, *mod_colors, *seed, job.key),
        TileSource::Seed { family, seed } => render_seed_tile(family, *seed, job.key),
    }
}
