//! GGUF weights used where they are in the file, mapped into memory, rather
//! than read into memory of the process's own.
//!
//! candle reads every tensor of a GGUF file into a `Vec` of its own (130 MB
//! for the search model, over a gigabyte for the 1.7B summary model): while
//! a model was loaded that much was anonymous memory, which the system can
//! only swap out, and which, freed, left the allocator's heap fragmented.
//! Mapped, the weights are the file's pages: read in as they are used,
//! shared with the system's file cache, and dropped by the system under
//! memory pressure (read in again from the file when next used) rather
//! than swapped. Unloading a model unmaps them, and all of it is gone at
//! once.
//!
//! A tensor is mapped as a `Mapped` block slice, which candle's CPU kernels
//! use through `QuantizedType` exactly as they use its own `Vec`s (and
//! repack from, as they do from those). A tensor whose bytes don't sit at
//! its block type's alignment in the file (a translation package whose
//! GGUF part isn't aligned) is read into memory as candle reads it.
//!
//! Model files are only ever replaced by renaming a finished download over
//! them, never written in place, so a mapping never sees its bytes change
//! or its file cut short under it.
use candle_core::quantized::k_quants::{
    BlockQ2K, BlockQ3K, BlockQ4_0, BlockQ4_1, BlockQ4K, BlockQ5_0, BlockQ5_1, BlockQ5K, BlockQ6K,
    BlockQ8_0, BlockQ8_1, BlockQ8K, GgmlType,
};
use candle_core::quantized::{GgmlDType, QMatMul, QStorage, QTensor, QuantizedType, gguf_file};
use candle_core::{CpuStorage, Device, Result, bail};
use half::{bf16, f16};
use std::io::{Read, Seek};
use std::marker::PhantomData;
use std::path::Path;
use std::sync::Arc;

/// Where a network's tensors come from: a mapped file (`Gguf`), or any
/// reader, its tensors read into memory (in-memory test models, and
/// `models/translation/tool`'s).
pub trait TensorSource {
    fn tensor(
        &mut self,
        content: &gguf_file::Content,
        name: &str,
        device: &Device,
    ) -> Result<QTensor>;
}

impl<R: Read + Seek> TensorSource for R {
    fn tensor(
        &mut self,
        content: &gguf_file::Content,
        name: &str,
        device: &Device,
    ) -> Result<QTensor> {
        content.tensor(self, name, device)
    }
}

/// A GGUF file, or a GGUF part of a larger file, mapped.
pub struct Gguf {
    map: Arc<memmap2::Mmap>,
    /// Where the GGUF bytes are in the mapping, and how many.
    start: usize,
    len: usize,
}

impl Gguf {
    /// The GGUF file at `path`, and its header.
    pub fn open(path: &Path) -> Result<(Gguf, gguf_file::Content)> {
        let file = crate::sys::fs::File::open(path)?;
        let len = usize::try_from(file.metadata()?.len())
            .map_err(|_| candle_core::Error::Msg("the model is too large".into()))?;
        Self::open_part(&file, 0, len)
    }

    /// The `len` bytes of `file` from `start`, a GGUF file of their own
    /// (its offsets and alignment count from their start), and its header.
    pub fn open_part(
        file: &crate::sys::fs::File,
        start: usize,
        len: usize,
    ) -> Result<(Gguf, gguf_file::Content)> {
        let size = file.metadata()?.len();
        if start.checked_add(len).is_none_or(|end| end as u64 > size) {
            bail!("the model file is cut short");
        }
        // Safety: model files are never written in place once installed
        // (see the module's comment), so the bytes mapped stay as they are
        // while the mapping lives.
        let map = unsafe { memmap2::Mmap::map(file)? };
        // Read soon, in the background: the first answer needn't wait for
        // every page to be read as the network first touches it.
        #[cfg(unix)]
        let _ = map.advise_range(memmap2::Advice::WillNeed, start, len);
        let gguf = Gguf {
            map: Arc::new(map),
            start,
            len,
        };
        let content = gguf_file::Content::read(&mut std::io::Cursor::new(gguf.bytes()))?;
        Ok((gguf, content))
    }

    fn bytes(&self) -> &[u8] {
        &self.map[self.start..self.start + self.len]
    }

    /// Every tensor the header names.
    pub fn all(
        &mut self,
        content: &gguf_file::Content,
        device: &Device,
    ) -> Result<std::collections::HashMap<String, Arc<QTensor>>> {
        content
            .tensor_infos
            .keys()
            .map(|name| Ok((name.clone(), Arc::new(self.tensor(content, name, device)?))))
            .collect()
    }
}

impl TensorSource for Gguf {
    fn tensor(
        &mut self,
        content: &gguf_file::Content,
        name: &str,
        device: &Device,
    ) -> Result<QTensor> {
        let Some(info) = content.tensor_infos.get(name) else {
            bail!("cannot find tensor info for {name}")
        };
        let dtype = info.ggml_dtype;
        let elems = info.shape.elem_count();
        let block = dtype.block_size();
        if !elems.is_multiple_of(block) {
            bail!("{name}'s size isn't whole blocks");
        }
        let bytes = elems / block * dtype.type_size();
        let at = content
            .tensor_data_offset
            .checked_add(info.offset)
            .and_then(|at| usize::try_from(at).ok())
            .filter(|at| at.checked_add(bytes).is_some_and(|end| end <= self.len));
        let Some(at) = at else {
            bail!("{name} lies past the end of the model file")
        };
        let storage = match device {
            Device::Cpu => {
                let owner: Arc<dyn Send + Sync> = self.map.clone();
                let ptr = self.map.as_ptr() as usize + self.start + at;
                borrowed_storage(owner, ptr, dtype, bytes)
            }
            _ => None,
        };
        match storage {
            Some(storage) => QTensor::new(QStorage::Cpu(storage), info.shape.clone()),
            // Not at its alignment (or not for the CPU): read as candle does.
            None => content.tensor(&mut std::io::Cursor::new(self.bytes()), name, device),
        }
    }
}

/// A quantized matrix multiplied with candle's plain kernels, straight from
/// its blocks. `QMatMul` repacks a matrix into a layout of its own the first
/// time it's used (x86 with AVX2, ARM) and keeps that for as long as the
/// matrix: anonymous memory as large as the weights again, on top of the
/// file's pages it was read from (2.3 GB for the 1.7B summary model rather
/// than 1.1 GB). The repacked kernels are twice as fast over many rows,
/// so a pass over a long prompt takes `packed` for the while it runs.
pub struct Matrix {
    tensor: Arc<QTensor>,
    rows: usize,
    cols: usize,
}

impl Matrix {
    pub fn new(tensor: QTensor) -> Result<Matrix> {
        let (rows, cols) = tensor.shape().dims2()?;
        if !cols.is_multiple_of(tensor.dtype().block_size()) {
            bail!("a matrix's rows aren't whole blocks");
        }
        Ok(Matrix {
            tensor: Arc::new(tensor),
            rows,
            cols,
        })
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    /// The matrix as `QMatMul`, whose repacked copy goes when it's dropped.
    pub fn packed(&self) -> Result<QMatMul> {
        let bytes = self.tensor.data()?;
        let at = bytes.as_ptr() as usize;
        let len = bytes.len();
        drop(bytes);
        let owner: Arc<dyn Send + Sync> = self.tensor.clone();
        let Some(storage) = borrowed_storage(owner, at, self.tensor.dtype(), len) else {
            bail!("a matrix's blocks aren't where they should be");
        };
        let tensor = QTensor::new(QStorage::Cpu(storage), self.tensor.shape().clone())?;
        QMatMul::from_arc(Arc::new(tensor))
    }

    pub fn tensor(&self) -> &Arc<QTensor> {
        &self.tensor
    }

    /// `x` (… × cols) times the matrix's transpose: … × rows.
    pub fn forward(&self, x: &candle_core::Tensor) -> Result<candle_core::Tensor> {
        let x = x.to_dtype(candle_core::DType::F32)?.contiguous()?;
        let mut dims = x.dims().to_vec();
        let Some(last) = dims.last_mut() else {
            bail!("a matrix times a scalar")
        };
        if *last != self.cols {
            bail!("a matrix of {} columns times rows of {}", self.cols, *last);
        }
        *last = self.rows;
        let m = x.elem_count() / self.cols;
        let mut dst = vec![0f32; m * self.rows];
        {
            let (storage, layout) = x.storage_and_layout();
            let candle_core::Storage::Cpu(CpuStorage::F32(data)) = &*storage else {
                bail!("a matrix times rows not on the CPU")
            };
            let lhs = &data[layout.start_offset()..layout.start_offset() + m * self.cols];
            let blocks = self.tensor.data()?;
            let mkn = (m, self.cols, self.rows);
            multiply(self.tensor.dtype(), &blocks, mkn, lhs, &mut dst)?;
        }
        candle_core::Tensor::from_vec(dst, dims, &Device::Cpu)
    }
}

fn multiply(
    dtype: GgmlDType,
    bytes: &[u8],
    mkn: (usize, usize, usize),
    lhs: &[f32],
    dst: &mut [f32],
) -> Result<()> {
    fn of<T: GgmlType>(
        bytes: &[u8],
        mkn: (usize, usize, usize),
        lhs: &[f32],
        dst: &mut [f32],
    ) -> Result<()> {
        let (_, k, n) = mkn;
        let size = std::mem::size_of::<T>();
        if !(bytes.as_ptr() as usize).is_multiple_of(std::mem::align_of::<T>())
            || bytes.len() != n * (k / T::BLCK_SIZE) * size
        {
            bail!("a matrix's blocks aren't where they should be");
        }
        // Safety: aligned and sized for `T` (checked above), and blocks are
        // plain data, valid for any bits.
        let blocks =
            unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast::<T>(), bytes.len() / size) };
        candle_core::quantized::k_quants::matmul(mkn, lhs, blocks, dst)
    }
    match dtype {
        GgmlDType::F32 => of::<f32>(bytes, mkn, lhs, dst),
        GgmlDType::F16 => of::<f16>(bytes, mkn, lhs, dst),
        GgmlDType::BF16 => of::<bf16>(bytes, mkn, lhs, dst),
        GgmlDType::Q4_0 => of::<BlockQ4_0>(bytes, mkn, lhs, dst),
        GgmlDType::Q4_1 => of::<BlockQ4_1>(bytes, mkn, lhs, dst),
        GgmlDType::Q5_0 => of::<BlockQ5_0>(bytes, mkn, lhs, dst),
        GgmlDType::Q5_1 => of::<BlockQ5_1>(bytes, mkn, lhs, dst),
        GgmlDType::Q8_0 => of::<BlockQ8_0>(bytes, mkn, lhs, dst),
        GgmlDType::Q8_1 => of::<BlockQ8_1>(bytes, mkn, lhs, dst),
        GgmlDType::Q2K => of::<BlockQ2K>(bytes, mkn, lhs, dst),
        GgmlDType::Q3K => of::<BlockQ3K>(bytes, mkn, lhs, dst),
        GgmlDType::Q4K => of::<BlockQ4K>(bytes, mkn, lhs, dst),
        GgmlDType::Q5K => of::<BlockQ5K>(bytes, mkn, lhs, dst),
        GgmlDType::Q6K => of::<BlockQ6K>(bytes, mkn, lhs, dst),
        GgmlDType::Q8K => of::<BlockQ8K>(bytes, mkn, lhs, dst),
    }
}

/// `bytes` bytes at address `at`, blocks of `dtype` that `owner` keeps
/// (a mapping, or a tensor), without a copy; `None` if they aren't at the
/// block type's alignment. The caller vouches that `owner` holds those
/// bytes, unchanging, for as long as it lives.
fn borrowed_storage(
    owner: Arc<dyn Send + Sync>,
    at: usize,
    dtype: GgmlDType,
    bytes: usize,
) -> Option<Box<dyn QuantizedType>> {
    fn of<T: GgmlType + 'static>(
        owner: Arc<dyn Send + Sync>,
        at: usize,
        bytes: usize,
    ) -> Option<Box<dyn QuantizedType>> {
        if !at.is_multiple_of(std::mem::align_of::<T>())
            || !bytes.is_multiple_of(std::mem::size_of::<T>())
        {
            return None;
        }
        Some(Box::new(Mapped::<T> {
            _owner: owner,
            at,
            len: bytes / std::mem::size_of::<T>(),
            kind: PhantomData,
        }))
    }
    match dtype {
        GgmlDType::F32 => of::<f32>(owner, at, bytes),
        GgmlDType::F16 => of::<f16>(owner, at, bytes),
        GgmlDType::BF16 => of::<bf16>(owner, at, bytes),
        GgmlDType::Q4_0 => of::<BlockQ4_0>(owner, at, bytes),
        GgmlDType::Q4_1 => of::<BlockQ4_1>(owner, at, bytes),
        GgmlDType::Q5_0 => of::<BlockQ5_0>(owner, at, bytes),
        GgmlDType::Q5_1 => of::<BlockQ5_1>(owner, at, bytes),
        GgmlDType::Q8_0 => of::<BlockQ8_0>(owner, at, bytes),
        GgmlDType::Q8_1 => of::<BlockQ8_1>(owner, at, bytes),
        GgmlDType::Q2K => of::<BlockQ2K>(owner, at, bytes),
        GgmlDType::Q3K => of::<BlockQ3K>(owner, at, bytes),
        GgmlDType::Q4K => of::<BlockQ4K>(owner, at, bytes),
        GgmlDType::Q5K => of::<BlockQ5K>(owner, at, bytes),
        GgmlDType::Q6K => of::<BlockQ6K>(owner, at, bytes),
        GgmlDType::Q8K => of::<BlockQ8K>(owner, at, bytes),
    }
}

/// `len` blocks of `T` at address `at`, which `_owner` (a mapping, or a
/// tensor) keeps while any tensor uses them. What candle does with its own
/// `Vec<T>`, on these.
struct Mapped<T> {
    _owner: Arc<dyn Send + Sync>,
    at: usize,
    len: usize,
    kind: PhantomData<T>,
}

impl<T: GgmlType> Mapped<T> {
    fn blocks(&self) -> &[T] {
        // Safety: `borrowed_storage`'s callers vouch that `_owner` holds
        // the range unchanging (a read-only mapping, the range checked to
        // be in it by `Gguf::tensor`; a tensor's own blocks), and it
        // checked `T`'s alignment and size; the blocks are plain data
        // (bytes, f16s and f32s), valid for any bits.
        unsafe { std::slice::from_raw_parts(self.at as *const T, self.len) }
    }
}

impl<T: GgmlType + Send + Sync + 'static> QuantizedType for Mapped<T> {
    fn dtype(&self) -> GgmlDType {
        T::DTYPE
    }

    fn matmul_t(&self, mkn: (usize, usize, usize), lhs: &[f32], dst: &mut [f32]) -> Result<()> {
        candle_core::quantized::k_quants::matmul(mkn, lhs, self.blocks(), dst)
    }

    fn matmul_t_f16(&self, mkn: (usize, usize, usize), lhs: &[f16], dst: &mut [f16]) -> Result<()> {
        candle_core::quantized::k_quants::matmul_f16(mkn, lhs, self.blocks(), dst)
    }

    fn embedding(&self, ids: &[u32], rows: usize, hidden: usize) -> Result<CpuStorage> {
        if !hidden.is_multiple_of(T::BLCK_SIZE) {
            bail!(
                "quantized embedding hidden size {hidden} is not divisible by block size {}",
                T::BLCK_SIZE
            )
        }
        let row_blocks = hidden / T::BLCK_SIZE;
        let blocks = self.blocks();
        if blocks.len() != rows * row_blocks {
            bail!(
                "quantized tensor has {} blocks, expected {}",
                blocks.len(),
                rows * row_blocks
            )
        }
        let mut out = vec![0f32; ids.len() * hidden];
        for (out_row, &row) in ids.iter().enumerate() {
            let row = row as usize;
            if row >= rows {
                bail!("embedding id {row} is out of range for {rows} rows")
            }
            T::to_float(
                &blocks[row * row_blocks..(row + 1) * row_blocks],
                &mut out[out_row * hidden..(out_row + 1) * hidden],
            );
        }
        Ok(CpuStorage::F32(out))
    }

    fn dequantize(&self, elem_count: usize) -> Result<CpuStorage> {
        let mut ys = vec![0f32; elem_count];
        T::to_float(self.blocks(), &mut ys);
        Ok(CpuStorage::F32(ys))
    }

    fn storage_size_in_bytes(&self) -> usize {
        self.len * std::mem::size_of::<T>()
    }

    fn as_ptr(&self) -> *const u8 {
        self.blocks().as_ptr().cast()
    }

    fn block_size(&self) -> usize {
        T::BLCK_SIZE
    }

    // Quantizing writes into storage candle made for it (`qzeros`), never
    // into a model's weights: a mapping is read-only, and these are never
    // asked to.
    fn from_float(&mut self, _xs: &[f32]) {
        debug_assert!(false, "a mapped model's weights are never written");
    }

    fn from_float_imatrix(&mut self, _xs: &[f32], _imatrix_weights: &[f32], _n_per_row: usize) {
        debug_assert!(false, "a mapped model's weights are never written");
    }

    fn size(&self) -> usize {
        self.len * std::mem::size_of::<T>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// A file of a few tensors, written by candle: mapped, each is the
    /// same as candle reads it, and works the same in a multiplication and
    /// an embedding lookup.
    #[test]
    fn mapped_tensors_are_the_ones_candle_reads() -> Result<()> {
        use candle_core::{Module, Tensor};
        let device = Device::Cpu;
        let values: Vec<f32> = (0..64 * 256)
            .map(|i| ((i % 97) as f32 - 48.) / 13.)
            .collect();
        let matrix = Tensor::from_vec(values, (64, 256), &device)?;
        let q8 = QTensor::quantize(&matrix, GgmlDType::Q8_0)?;
        let q4k = QTensor::quantize(&matrix, GgmlDType::Q4K)?;
        let bias = QTensor::quantize(&Tensor::arange(0f32, 64., &device)?, GgmlDType::F32)?;
        let dir = crate::sys::temp_dir().join(format!("picacho-mapped-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let path = dir.join("model.gguf");
        let mut file = crate::sys::fs::File::create(&path)?;
        gguf_file::write(
            &mut file,
            &[],
            &[("bias", &bias), ("q4k", &q4k), ("q8", &q8)],
        )?;
        drop(file);

        let (mut gguf, content) = Gguf::open(&path)?;
        let mut read = std::io::BufReader::new(crate::sys::fs::File::open(&path)?);
        let x = Tensor::from_vec(
            (0..3 * 256)
                .map(|i| (i % 7) as f32 - 3.)
                .collect::<Vec<_>>(),
            (3, 256),
            &device,
        )?;
        for name in ["bias", "q4k", "q8"] {
            let mapped = gguf.tensor(&content, name, &device)?;
            let copied = TensorSource::tensor(&mut read, &content, name, &device)?;
            assert_eq!(mapped.dtype(), copied.dtype());
            assert_eq!(mapped.shape(), copied.shape());
            assert_eq!(mapped.data()?, copied.data()?, "{name}");
            if name != "bias" {
                let matrix = Matrix::new(gguf.tensor(&content, name, &device)?)?;
                let plain = matrix.forward(&x)?.to_vec2::<f32>()?;
                let packed = matrix.packed()?.forward(&x)?.to_vec2::<f32>()?;
                let (mapped, copied) = (Arc::new(mapped), Arc::new(copied));
                let a = candle_core::quantized::QMatMul::from_arc(mapped.clone())?.forward(&x)?;
                let b = candle_core::quantized::QMatMul::from_arc(copied.clone())?.forward(&x)?;
                let a = a.to_vec2::<f32>()?;
                assert_eq!(a, b.to_vec2::<f32>()?, "{name}");
                // Candle's kernels, plain or repacked, sum in their own order.
                for (other, kind) in [(&plain, "plain"), (&packed, "packed")] {
                    for (r, s) in a.iter().flatten().zip(other.iter().flatten()) {
                        assert!((r - s).abs() <= 1e-3 * r.abs().max(1.), "{name} {kind}");
                    }
                }
                let ids = Tensor::new(&[3u32, 0, 63], &device)?;
                assert_eq!(
                    mapped.embedding(&ids)?.to_vec2::<f32>()?,
                    copied.embedding(&ids)?.to_vec2::<f32>()?
                );
            }
        }
        // The file can go while mapped (Unix): the mapping keeps its pages.
        let all = gguf.all(&content, &device)?;
        drop(gguf);
        assert_eq!(all.len(), 3);
        let _ = crate::sys::fs::remove_dir_all(&dir);
        assert_eq!(all["q8"].dequantize(&device)?.dims(), [64, 256]);
        Ok(())
    }

    /// A part of a larger file that isn't at its blocks' alignment is
    /// read as candle reads it, and comes out the same.
    #[test]
    fn misaligned_parts_are_read_instead() -> Result<()> {
        let device = Device::Cpu;
        let t = candle_core::Tensor::arange(0f32, 256., &device)?.reshape((8, 32))?;
        let q = QTensor::quantize(&t, GgmlDType::F32)?;
        let mut gguf_bytes = std::io::Cursor::new(Vec::new());
        gguf_file::write(&mut gguf_bytes, &[], &[("t", &q)])?;
        let gguf_bytes = gguf_bytes.into_inner();
        let dir = crate::sys::temp_dir().join(format!("picacho-mapped-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let path = dir.join("package");
        // Three bytes before it: its f32s are off their alignment.
        let mut package = b"abc".to_vec();
        package.extend_from_slice(&gguf_bytes);
        package.extend_from_slice(b"after");
        crate::sys::fs::write(&path, &package)?;
        let file = crate::sys::fs::File::open(&path)?;
        let (mut gguf, content) = Gguf::open_part(&file, 3, gguf_bytes.len())?;
        let read = gguf.tensor(&content, "t", &device)?;
        assert_eq!(
            read.dequantize(&device)?.to_vec2::<f32>()?,
            t.to_vec2::<f32>()?
        );
        assert!(
            Gguf::open_part(&file, 3, package.len()).is_err(),
            "past the end"
        );
        let _ = crate::sys::fs::remove_dir_all(&dir);
        Ok(())
    }
}
