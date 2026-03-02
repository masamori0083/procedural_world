#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LodLevel {
    Near,
    Mid,
    Far,
}

impl LodLevel {
    // 各LODで使う頂点解像度。値は境界共有しやすいように 2^n + 1 形式に寄せる。
    pub fn vertices_per_side(self) -> u32 {
        match self {
            LodLevel::Near => 65,
            LodLevel::Mid => 33,
            LodLevel::Far => 17,
        }
    }
}
