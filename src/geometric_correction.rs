use opencv::Error;
use opencv::core::BORDER_CONSTANT;
use opencv::{
    Result, calib3d,
    core::{self as cv, Mat},
    imgcodecs, imgproc,
    prelude::*,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct CameraConfig {
    pub camera_matrix: [[f64; 3]; 3],
    pub dist_coeffs: Vec<f64>,
}

pub fn undistort_image(img_path: &str, output_path: &str, config: &CameraConfig) -> Result<()> {
    let src = imgcodecs::imread(img_path, imgcodecs::IMREAD_COLOR)?;
    if src.empty() {
        return Err(Error::new(0, "Image empty").into());
    }

    let size = src.size()?;

    let camera_matrix = Mat::from_slice_2d(&[
        &config.camera_matrix[0],
        &config.camera_matrix[1],
        &config.camera_matrix[2],
    ])?;

    let dist_coeffs = Mat::from_slice(&config.dist_coeffs)?;

    // Maps (générés une fois)
    let mut map_x = Mat::default();
    let mut map_y = Mat::default();

    calib3d::init_undistort_rectify_map(
        &camera_matrix,
        &dist_coeffs,
        &Mat::eye(3, 3, cv::CV_64F)?, // R = identité
        &camera_matrix,               // même matrice (pas de crop/zoom)
        size,
        cv::CV_32FC1,
        &mut map_x,
        &mut map_y,
    )?;

    // Applique remap
    let mut dst = Mat::default();
    imgproc::remap(
        &src,
        &mut dst,
        &map_x,
        &map_y,
        imgproc::INTER_LINEAR,
        BORDER_CONSTANT,
        cv::Scalar::new(0.0, 0.0, 0.0, 0.0),
    )?;

    imgcodecs::imwrite(output_path, &dst, &cv::Vector::new())?;

    println!("Image undistorted sauvegardée : {}", output_path);

    Ok(())
}

pub fn undistort_image_bytes(input_bytes: &[u8], config: &CameraConfig) -> Result<Vec<u8>> {
    let temp_in = std::env::temp_dir().join("veno_temp_in.png");
    let temp_out = std::env::temp_dir().join("veno_temp_out.png");

    std::fs::write(&temp_in, input_bytes).map_err(|e| Error::new(0, e.to_string()))?;

    undistort_image(temp_in.to_str().unwrap(), temp_out.to_str().unwrap(), config)?;

    let out_bytes = std::fs::read(&temp_out).map_err(|e| Error::new(0, e.to_string()))?;
    
    // Cleanup temporary files
    let _ = std::fs::remove_file(&temp_in);
    let _ = std::fs::remove_file(&temp_out);

    Ok(out_bytes)
}
