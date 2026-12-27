// Datos aportados por el usuario y contrastados con las dos tablas CT.
// No se ejecuta código Lua ni se inyectan rutinas en el juego.
pub const EXE: &str = "FFRS-Win64-Shipping.exe";
pub const BUILD: &str = "27109489";
pub const SHA256: &str = "b0b3829b3aceeba7767656b7ede8aff6eb4c6e4d565e543b3ed15a3488e84221";
pub const NAME_POOL_HINT: usize = 0x9CA1280;
pub const OBJECT_ARRAY_HINT: usize = 0x9D84DD0;
pub const OBJECT_ITEM: usize = 24;
pub const OBJECTS_PER_CHUNK: usize = 65536;
pub const RELATION_OFFSET: usize = 0x10A;
pub const EXP_OFFSET: usize = 0x21C;
pub const GIL_OFFSET: usize = 0x220;
pub const MRP_OFFSET: usize = 0x28;
pub const MAX_REWARD: i32 = 100_000_000;
// Firmas de comprobación de la tabla Katzy para la build objetivo, sin parche.
pub const BUILD_CHECKS: &[(usize, &str)] = &[
    (85034827, "8b 40 28 48 83 c4 28 c3 b8 ff ff ff ff 48 83 c4 28 c3 cc cc cc 48 89 5c 24 18 55 56 41 56 48 83"),
    (85131031, "3b f0 0f 4c c6 33 c9 85 c0 0f 4f c8 89 4b 04 48 8b 5c 24 30 48 8b 74 24 38 48 83 c4 20 5f c3 cc"),
];
pub const NAME_PATTERNS: &[(&str, usize, usize)] = &[
    ("48 8D 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? C6 05 ?? ?? ?? ?? 01", 3, 7),
    ("74 09 48 8D 15 ?? ?? ?? ?? EB 16", 5, 9),
];
pub const ARRAY_PATTERN: (&str, usize, usize) =
    ("48 8B 05 ?? ?? ?? ?? 48 8B 0C C8", 3, 7);
pub const DIFFICULTY_PATTERN: (&str, usize, usize) = (
    "48 83 EC 28 48 8B 05 ?? ?? ?? ?? 48 85 C0 75 17 E8 ?? 00 00 00 48 85 C0 75 0D F3 0F 10 05 ?? ?? ?? ?? 48 83 C4 28 C3 F3 0F 10 40 28",
    7, 11,
);
