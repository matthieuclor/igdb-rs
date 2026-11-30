const IMAGE_URL: &str = "https://images.igdb.com/igdb/image/upload";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSize {
    CoverSmall,
    CoverBig,
    ScreenshotMed,
    ScreenshotBig,
    ScreenshotHuge,
    LogoMed,
    Thumb,
    Micro,
    Hd720,
    Hd1080,
}

impl ImageSize {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CoverSmall => "cover_small",
            Self::CoverBig => "cover_big",
            Self::ScreenshotMed => "screenshot_med",
            Self::ScreenshotBig => "screenshot_big",
            Self::ScreenshotHuge => "screenshot_huge",
            Self::LogoMed => "logo_med",
            Self::Thumb => "thumb",
            Self::Micro => "micro",
            Self::Hd720 => "720p",
            Self::Hd1080 => "1080p",
        }
    }
}

pub fn image_url(image_id: &str, size: ImageSize) -> String {
    format!("{IMAGE_URL}/t_{}/{image_id}.jpg", size.as_str())
}

pub fn image_url_2x(image_id: &str, size: ImageSize) -> String {
    format!("{IMAGE_URL}/t_{}_2x/{image_id}.jpg", size.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_image_urls() {
        assert_eq!(
            image_url("co217m", ImageSize::CoverBig),
            "https://images.igdb.com/igdb/image/upload/t_cover_big/co217m.jpg"
        );
        assert_eq!(
            image_url_2x("co217m", ImageSize::CoverBig),
            "https://images.igdb.com/igdb/image/upload/t_cover_big_2x/co217m.jpg"
        );
    }

    #[test]
    fn names_every_size() {
        let names = [
            ImageSize::CoverSmall,
            ImageSize::CoverBig,
            ImageSize::ScreenshotMed,
            ImageSize::ScreenshotBig,
            ImageSize::ScreenshotHuge,
            ImageSize::LogoMed,
            ImageSize::Thumb,
            ImageSize::Micro,
            ImageSize::Hd720,
            ImageSize::Hd1080,
        ]
        .map(ImageSize::as_str);

        assert_eq!(
            names,
            [
                "cover_small",
                "cover_big",
                "screenshot_med",
                "screenshot_big",
                "screenshot_huge",
                "logo_med",
                "thumb",
                "micro",
                "720p",
                "1080p"
            ]
        );
    }
}
