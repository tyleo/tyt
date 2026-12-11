use tyt::{DependenciesImpl, Error, Tyt};
use vxl::Error as VxlError;

fn main() {
    ty_clap::run_bin(
        "tyt",
        "Tyleo's tools: command-line utilities for working with files, images, materials, \
         voxels, and more",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        |tyt: Tyt| match tyt.execute(DependenciesImpl) {
            // A vxl usage error exits through clap's formatting, as `vxl` itself does.
            Err(Error::Vxl(VxlError::Usage(clap_error))) => clap_error.exit(),
            result => result,
        },
    );
}
