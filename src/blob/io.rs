impl Blob {
    pub(crate) fn load(&mut self, filename: Option<&str>) -> io::Result<()> {
        self.clear_contents();
        self.started_empty_unnamed = filename.is_none();

        let Some(name) = filename else {
            self.filename = None;
            return Ok(());
        };

        self.filename = Some(name.to_string());

        let path = Path::new(name);
        let metadata = match path.metadata() {
            Ok(metadata) => metadata,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(err) => return Err(err),
        };

        let mut file = File::open(path)?;
        let mut len = supported_len(metadata.len())?;

        #[cfg(unix)]
        let is_block = metadata.file_type().is_block_device();
        #[cfg(not(unix))]
        let is_block = false;

        if metadata.is_file() {
            self.storage = if len >= CONFIG_LARGE_FILESIZE {
                BlobStorage::Fixed
            } else {
                BlobStorage::Resizable
            };
        } else if is_block {
            len = supported_len(file.seek(SeekFrom::End(0))?)?;
            file.seek(SeekFrom::Start(0))?;
            self.storage = BlobStorage::Fixed;
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsupported file type",
            ));
        }

        if len > 0 {
            self.data.resize(len, 0);
            file.read_exact(&mut self.data)?;
        }

        if self.is_fixed_size() && len > 0 {
            let pages = len.div_ceil(PAGE_SIZE);
            self.dirty_pages = Some(vec![0; pages.div_ceil(8)]);
        }

        Ok(())
    }

    pub(crate) fn load_stream<R: Read>(&mut self, mut input: R) -> io::Result<()> {
        self.clear_contents();
        self.filename = None;
        self.started_empty_unnamed = false;
        input.read_to_end(&mut self.data)?;
        Ok(())
    }

    pub(crate) fn save(&mut self, filename: Option<&str>) -> Result<(), BlobSaveError> {
        let save_as = filename.is_some();
        let Some(path) = filename.map(str::to_owned).or_else(|| self.filename.clone()) else {
            return Err(BlobSaveError::Filename);
        };

        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .map_err(map_open_error)?;

        let metadata = file.metadata().map_err(|_| BlobSaveError::Io)?;
        if metadata.is_file() {
            file.set_len(self.len() as u64)
                .map_err(|_| BlobSaveError::Io)?;
        }

        if let Some(dirty) = &self.dirty_pages
            && !save_as
        {
            for i in (0..self.len()).step_by(PAGE_SIZE) {
                let page = i / PAGE_SIZE;
                let idx = page / 8;
                let bit = page % 8;
                if dirty[idx] & (1 << bit) == 0 {
                    continue;
                }
                let len = PAGE_SIZE.min(self.len() - i);
                file.seek(SeekFrom::Start(i as u64))
                    .map_err(|_| BlobSaveError::Io)?;
                file.write_all(&self.data[i..i + len])
                    .map_err(|_| BlobSaveError::Io)?;
            }
        } else {
            file.seek(SeekFrom::Start(0))
                .map_err(|_| BlobSaveError::Io)?;
            file.write_all(&self.data).map_err(|_| BlobSaveError::Io)?;
        }

        file.flush().map_err(|_| BlobSaveError::Io)?;
        if let Some(dirty) = &mut self.dirty_pages {
            dirty.fill(0);
        }
        if let Some(name) = filename {
            self.filename = Some(name.to_string());
            self.started_empty_unnamed = false;
        }
        self.saved_dist = 0;
        Ok(())
    }
}

fn supported_len(len: u64) -> io::Result<usize> {
    usize::try_from(len)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "file is too large"))
}

fn map_open_error(err: io::Error) -> BlobSaveError {
    match err.kind() {
        io::ErrorKind::NotFound => BlobSaveError::Nonexistent,
        io::ErrorKind::PermissionDenied => BlobSaveError::Permissions,
        _ => {
            #[cfg(unix)]
            {
                if err.raw_os_error() == Some(libc::ETXTBSY) {
                    return BlobSaveError::Busy;
                }
            }
            BlobSaveError::Io
        }
    }
}
