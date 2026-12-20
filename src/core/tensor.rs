use crate::core::shape::Shape;
use crate::core::dtype::DType;
use crate::backend::device::Device;
use crate::memory::storage::TensorStorage;

pub struct Tensor {
    shape: Shape,
    dtype: DType,
    device: Device,
    storage: TensorStorage,
}

impl Tensor {
    pub fn shape(&self) -> &Shape {
        &self.shape
    }

    pub fn dtype(&self) -> DType {
        self.dtype
    }

    pub fn device(&self) -> Device {
        self.device
    }
}