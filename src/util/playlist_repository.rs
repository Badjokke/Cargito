use std::{io::Error, path::Path};

pub struct PlaylistRepository {}
//TODO modify ffmpegs output to better handle index or segment load
impl PlaylistRepository {
    const MOVIE_DATA_FOLDER: &str = "/home/jirka/test_movie";
    const MASTER_FILE_NAME: &str = "master.m3u8";
    const PLAYLIST_FILE_NAME: &str = "index.m3u8";

    pub fn load_master_playlist(movie_name: &String) -> Result<Vec<u8>, Error> {
        println!("Loading master_playlist for movie {movie_name}");
        let path = Self::create_master_playlist_path(movie_name);
        println!("Path to master_playlist: {path}");
        std::fs::read(Path::new(&path))
    }

    pub fn load_media_file(
        movie_name: &String,
        quality: &String,
        media_file: &String,
    ) -> Result<Vec<u8>, Error> {
        println!("Loading media playlist for movie {movie_name}, quality: {quality}, media_file: {media_file}");
        let path = Self::create_media_playlist_path(movie_name, quality, media_file);
        println!("Path to media file: {path}");
        std::fs::read(Path::new(&path))
    }

    fn create_master_playlist_path(movie_name: &String) -> String {
        format!(
            "{}/{}/{}",
            Self::MOVIE_DATA_FOLDER,
            movie_name,
            Self::MASTER_FILE_NAME
        )
    }

    fn create_media_playlist_path(
        movie_name: &String,
        quality: &String,
        media_file: &String,
    ) -> String {
        format!(
            "{}/{}/{}/{}",
            Self::MOVIE_DATA_FOLDER,
            movie_name,
            quality,
            media_file
        )
    }
}
