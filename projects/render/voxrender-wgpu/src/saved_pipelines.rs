use crate::{Error, Result};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
};
use wgpu::{AdapterInfo, Device, Features, PipelineCache, PipelineCacheDescriptor, util};

/// A device's pipeline cache and the file it saves to, which a later start
/// reads back. Clones share the cache and the file.
#[derive(Clone)]
pub struct SavedPipelines {
    cache: PipelineCache,

    path: PathBuf,

    /// Held by each save, so two saves never write the partial file at once.
    gate: Arc<Mutex<()>>,
}

impl SavedPipelines {
    /// The cache of `device`, which runs on the adapter `info` describes,
    /// with what the file under `directory` saved. None where the device
    /// keeps no cache. A file from another driver leaves the cache empty.
    /// Errors if the file is there and does not read.
    pub fn open(device: &Device, info: &AdapterInfo, directory: &Path) -> Result<Option<Self>> {
        let Some(key) = util::pipeline_cache_key(info) else {
            return Ok(None);
        };

        if !device.features().contains(Features::PIPELINE_CACHE) {
            return Ok(None);
        }

        let path = directory.join(format!("{key}.bin"));

        let data = match fs::read(&path) {
            Ok(data) => Some(data),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(Error::pipelines(&path, error)),
        };

        // SAFETY: only `save` writes the file, from this cache's data, and
        // the file's name is the adapter's cache key.
        let cache = unsafe {
            device.create_pipeline_cache(&PipelineCacheDescriptor {
                label: Some("saved pipelines"),
                data: data.as_deref(),
                fallback: true,
            })
        };

        Ok(Some(SavedPipelines {
            cache,
            path,
            gate: Arc::default(),
        }))
    }

    /// The cache, for a pipeline to build through.
    pub fn cache(&self) -> &PipelineCache {
        &self.cache
    }

    /// Writes what the cache holds to its file, through a file beside it
    /// that then takes the file's place. Errors if the device gives none of
    /// the cache's data or either file does not write.
    pub fn save(&self) -> Result<()> {
        let data = self.cache.get_data().ok_or_else(|| Error::Pipelines {
            path: self.path.clone(),
            error: "the device gave none of the cache's data".to_owned(),
        })?;

        // The gate guards no value a holder's panic could leave broken.
        let _held = self.gate.lock().unwrap_or_else(PoisonError::into_inner);

        let partial = self.path.with_extension("partial");

        fs::write(&partial, data).map_err(|error| Error::pipelines(&partial, error))?;
        fs::rename(&partial, &self.path).map_err(|error| Error::pipelines(&self.path, error))
    }
}
