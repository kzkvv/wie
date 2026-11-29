use alloc::vec::Vec;

use jvm::{Array, ClassInstanceRef, Jvm, Result};
use jvm_class_proto::{java_class, java_methods};
use wie_backend::canvas::{ArgbPixel, PixelType, VecImageBuffer, encode_png};
use wie_jvm_support::WieJvmContext;
use wie_midp::classes::javax::microedition::lcdui::Image;

const CLASS: &str = "com/vodafone/util/ImageEncoder";

#[java_class(name = "com/vodafone/util/ImageEncoder", public)]
pub struct ImageEncoder;

#[java_methods]
impl ImageEncoder {
    #[method(public, static)]
    async fn create_encoder(jvm: &Jvm, _: &mut WieJvmContext, format: i32) -> Result<ClassInstanceRef<Self>> {
        if format != 0 {
            return Err(jvm
                .exception("java/lang/IllegalArgumentException", "Only PNG encoding is supported")
                .await);
        }
        Ok(jvm.instantiate_class(CLASS).await?.into())
    }

    #[method(public)]
    async fn encode_offscreen(
        jvm: &Jvm,
        _: &mut WieJvmContext,
        _: ClassInstanceRef<Self>,
        image: ClassInstanceRef<Image>,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> Result<ClassInstanceRef<Array<i8>>> {
        if image.is_null() {
            return Err(jvm.exception("java/lang/NullPointerException", "Image to encode").await);
        }
        let image = Image::image(jvm, &image).await?;
        let right = i64::from(x) + i64::from(width);
        let bottom = i64::from(y) + i64::from(height);
        if x < 0 || y < 0 || width <= 0 || height <= 0 || right > i64::from(image.width()) || bottom > i64::from(image.height()) {
            return Err(jvm
                .exception("java/lang/IllegalArgumentException", "Image region is outside the source")
                .await);
        }
        let mut pixels = Vec::new();
        for row in y..bottom as i32 {
            for column in x..right as i32 {
                pixels.push(ArgbPixel::from_color(image.get_pixel(column, row)));
            }
        }
        let region = VecImageBuffer::<ArgbPixel>::from_raw(width as u32, height as u32, pixels);
        let encoded = match encode_png(&region) {
            Ok(encoded) => encoded,
            Err(_) => return Err(jvm.exception("java/io/IOException", "PNG encoding failed").await),
        };
        let mut bytes = jvm.instantiate_array("B", encoded.len()).await?;
        jvm.array_raw_buffer_mut(&mut bytes).await?.write(0, &encoded)?;
        Ok(bytes.into())
    }
}
