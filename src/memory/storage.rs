pub enum TensorStorage {
    Cpu(Vec<u8>),

    // GPU storage будет добавлен через CubeCL.
}