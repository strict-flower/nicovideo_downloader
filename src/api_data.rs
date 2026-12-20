use serde::{Deserialize, Serialize};
use serde_json::Value;

macro_rules! adstruct {
    ($($name:ident { $($stname:ident $stcolon:tt $sttype:ty $(,)?)* }) *) => {
        $(
            #[derive(Serialize, Deserialize, Debug, Clone)]
            #[serde(rename_all = "camelCase")]
            pub struct $name {
                $(pub $stname $stcolon $sttype,)*
            }
        )*
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub enum ApiData {
    Old(ApiDataOld),
    V4(ApiDataV4),
}

impl ApiData {
    pub fn videos(&self) -> Vec<DomandVideo> {
        match self {
            Self::Old(x) => x.media.domand.videos.clone(),
            Self::V4(x) => x.media.contents.videos.clone(),
        }
    }

    pub fn audios(&self) -> Vec<DomandAudio> {
        match self {
            Self::Old(x) => x.media.domand.audios.clone(),
            Self::V4(x) => x.media.contents.audios.clone(),
        }
    }

    pub fn access_right_key(&self) -> &str {
        match self {
            Self::Old(x) => &x.media.domand.access_right_key,
            Self::V4(x) => &x.media.access_right_key,
        }
    }

    pub fn watch_track_id(&self) -> &str {
        match self {
            Self::Old(x) => &x.client.watch_track_id,
            Self::V4(x) => &x.client.watch_track_id,
        }
    }

    pub fn title(&self) -> &str {
        match self {
            Self::Old(x) => &x.video.title,
            Self::V4(x) => &x.video.title,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SeriesVideoV4 {
    #[serde(rename = "9d091f87")]
    pub _9d091f87: Option<bool>,
    pub acf68865: bool,
    pub count: VideoCount,
    pub duration: i32,
    pub id: String,
    pub is_channel_video: bool,
    pub is_muted: bool,
    pub is_payment_required: bool,
    pub latest_comment_summary: String,
    pub owner: VideoOwner,
    pub playback_position: Option<f64>,
    pub registered_at: String,
    pub require_sensitive_masking: bool,
    pub short_description: String,
    pub thumbnail: VideoThumbnailV4,
    pub title: String,
    pub r#type: String,
    pub video_live: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SeriesVideoOld {
    #[serde(rename = "9d091f87")]
    pub _9d091f87: Option<bool>,
    pub acf68865: bool,
    pub count: VideoCount,
    pub duration: i32,
    pub id: String,
    pub is_channel_video: bool,
    pub is_muted: bool,
    pub is_payment_required: bool,
    pub latest_comment_summary: String,
    pub owner: VideoOwner,
    pub playback_position: Option<f64>,
    pub registered_at: String,
    pub require_sensitive_masking: bool,
    pub short_description: String,
    pub thumbnail: VideoThumbnailOld,
    pub title: String,
    pub r#type: String,
    pub video_live: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VideoV4 {
    #[serde(rename = "9d091f87")]
    pub _9d091f87: Option<bool>,
    pub count: VideoCount,
    pub duration: i32,
    pub description: String,
    pub id: String,
    pub is_private: Option<bool>,
    pub is_deleted: Option<bool>,
    pub is_no_banner: Option<bool>,
    pub is_authentication_required: Option<bool>,
    pub is_embed_player_allowed: Option<bool>,
    pub is_gift_allowed: Option<bool>,
    pub rating: Option<VideoRating>,
    pub registered_at: String,
    pub thumbnail: VideoThumbnailV4,
    pub title: String,
    pub viewer: Option<VideoViewer>,
    pub watchable_user_type_for_payment: Option<String>,
    pub commentable_user_type_for_payment: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VideoOld {
    #[serde(rename = "9d091f87")]
    pub _9d091f87: Option<bool>,
    pub count: VideoCount,
    pub duration: i32,
    pub description: String,
    pub id: String,
    pub is_private: Option<bool>,
    pub is_deleted: Option<bool>,
    pub is_no_banner: Option<bool>,
    pub is_authentication_required: Option<bool>,
    pub is_embed_player_allowed: Option<bool>,
    pub is_gift_allowed: Option<bool>,
    pub rating: Option<VideoRating>,
    pub registered_at: String,
    pub thumbnail: VideoThumbnailOld,
    pub title: String,
    pub viewer: Option<VideoViewer>,
    pub watchable_user_type_for_payment: Option<String>,
    pub commentable_user_type_for_payment: Option<String>,
}

adstruct! {
    Client {
        nicosid: String,
        watch_id: String,
        watch_track_id: String,
    }

    AudioLoudness {
        integrated_loudness: f64,
        true_peak: f64,
    }

    TypewiseLoudness {
        r#type: String,
        value: f64,
    }

    AudioMetadata {
        bitrate: i32,
        sampling_rate: i32,
        loudness: AudioLoudness,
        level_index: i32,
        loudness_collection: Vec<TypewiseLoudness>,
    }

    MovieAudio {
        id: String,
        is_available: bool,
        metadata: AudioMetadata,
    }

    VideoResolution {
        width: i32,
        height: i32,
    }

    VideoMetadata {
        label: String,
        bitrate: i32,
        resolution: VideoResolution,
        level_index: i32,
        recommended_highest_audio_level_index: Option<i32>
    }

    MovieVideo {
        id: String,
        is_available: bool,
        metadata: VideoMetadata
    }

    SessionURL {
        url: String,
        is_well_known_port: bool,
        is_ssl: bool
    }

    Session {
        recipe_id: String,
        player_id: String,
        videos: Vec<String>,
        audios: Vec<String>,
        movies: Vec<String>,
        protocols: Vec<String>,
        auth_types: Value,
        service_user_id: String,
        token: String,
        signature: String,
        content_id: String,
        heartbeat_lifetime: i32,
        content_key_timeout: i32,
        priority: f32,
        transfer_presets: Vec<String>,
        urls: Vec<SessionURL>
    }

    StoryBoardImage {
        id: String
    }

    StoryBoard {
        content_id: String,
        images: Vec<StoryBoardImage>,
        session: Session,

    }

    DomandVideo {
        id: String,
        is_available: bool,
        label: String,
        bit_rate: i32,
        width: i32,
        height: i32,
        quality_level: i32,
        recommended_highest_audio_quality_level: Option<i32>
    }

    DomandAudio {
        id: String,
        is_available: bool,
        bit_rate: i32,
        sampling_rate: i32,
        integrated_loudness: f64,
        true_peak: f64,
        quality_level: i32,
        loudness_collection: Vec<TypewiseLoudness>,
    }

    VideoCount {
        view: i32,
        comment: i32,
        mylist: i32,
        like: i32
    }

    VideoOwner {
        icon_url: Option<String>,
        id: String,
        name: Option<String>,
        owner_type: String,
        r#type: String,
        visibility: String
    }

    VideoRating {
        is_adult: bool
    }

    VideoViewerLike {
        is_liked: bool,
        count: Option<Value>
    }

    VideoViewer {
        is_owner: bool,
        like: VideoViewerLike
    }

    VideoThumbnailOld {
        url: String
        middle_url: Option<String>,
        large_url: Option<String>,
        listing_url: Option<Value>,
        n_hd_url: Option<Value>,
        player: Option<Value>,
        ogp: Option<Value>,
    }

    SeriesVideosOld {
        first: Option<SeriesVideoOld>,
        next: Option<SeriesVideoOld>,
        prev: Option<SeriesVideoOld>
    }

    SeriesOld {
        description: String,
        id: i32,
        thumbnail_url: String,
        title: String,
        video: SeriesVideosV4
    }

    DomandOld {
        videos: Vec<DomandVideo>,
        audios: Vec<DomandAudio>,
        is_storyboard_available: bool,
        access_right_key: String
    }

    MediaOld {
        domand: DomandOld,
        delivery: Value,
        delivery_legacy: Option<Value>
    }

    ApiDataOld {
        ads: Option<Value>,
        category: Option<Value>,
        channel: Option<Value>,
        client: Client,
        comment: Option<Value>,
        community: Option<Value>,
        easy_comment: Option<Value>,
        external: Option<Value>,
        genre: Option<Value>,
        marquee: Option<Value>,
        media: MediaOld,
        ok_reason: Option<String>,
        owner: Option<Value>,
        payment: Option<Value>,
        pc_watch_page: Option<Value>,
        player: Option<Value>,
        ppv: Option<Value>,
        ranking: Option<Value>,
        series: Option<SeriesOld>,
        smartphone: Option<Value>,
        system: Option<Value>,
        tag: Value,
        video: VideoOld,
        video_ads: Option<Value>,
        video_live: Option<Value>,
        viewer: Option<Value>,
        waku: Option<Value>,
    }

    VideoThumbnailV4 {
        large: Option<String>,
        middle: Option<String>,
        normal: Option<String>,
        ogp: Option<String>,
        player: Option<String>,
        short: Option<String>,
    }

    SeriesVideosV4 {
        first: Option<SeriesVideoV4>,
        next: Option<SeriesVideoV4>,
        prev: Option<SeriesVideoV4>
    }

    SeriesV4 {
        description: String,
        id: i32,
        thumbnail_url: String,
        title: String,
        video: SeriesVideosV4
    }

    DomandV4 {
        videos: Vec<DomandVideo>,
        audios: Vec<DomandAudio>,
    }

    LowDataMode {
        audio_upper_limit: i32,
        video_upper_limit: i32
    }

    MediaV4 {
        contents: DomandV4,
        hls: Option<Value>,
        low_data_mode: LowDataMode,
        is_storyboard_available: bool,
        access_right_key: String
    }

    ApiDataV4 {
        ads: Option<Value>,
        category: Option<Value>,
        channel: Option<Value>,
        client: Client,
        comment: Option<Value>,
        community: Option<Value>,
        easy_comment: Option<Value>,
        external: Option<Value>,
        genre: Option<Value>,
        marquee: Option<Value>,
        media: MediaV4,
        ok_reason: Option<String>,
        owner: Option<Value>,
        payment: Option<Value>,
        pc_watch_page: Option<Value>,
        player: Option<Value>,
        ppv: Option<Value>,
        ranking: Option<Value>,
        series: Option<SeriesV4>,
        smartphone: Option<Value>,
        system: Option<Value>,
        tags: Value,
        video: VideoV4,
        video_ads: Option<Value>,
        video_live: Option<Value>,
        viewer: Option<Value>,
        waku: Option<Value>,
    }
}
