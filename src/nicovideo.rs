use crate::api_data::ApiData;
use crate::seiga::SeigaDownloader;
use crate::{Error, NicoVideoDownloader, UA_STRING};
use cookie::time::{Duration, OffsetDateTime};
use reqwest::header::{CONTENT_TYPE, ORIGIN, REFERER, USER_AGENT};
use reqwest::{Client, Response};
use reqwest_cookie_store::{CookieStore, CookieStoreMutex, RawCookie};
use scraper::{Html, Selector};
use serde_json::json;
use std::fs::File;
use std::io;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug)]
pub struct NicoVideo {
    client: Arc<Client>,
    cookies_path: PathBuf,
    cookies: Arc<CookieStoreMutex>,
}

impl NicoVideo {
    pub fn from_file(cookies_path: &Path) -> Result<Self, Error> {
        let cookies = {
            if !cookies_path.exists() {
                Ok::<CookieStore, io::Error>(CookieStore::default())
            } else {
                let reader = File::open(cookies_path).map(BufReader::new)?;
                Ok(CookieStore::load_json(reader).unwrap())
            }
        }?;

        let cookies_mutex = CookieStoreMutex::new(cookies);

        Self::from_cookie_store(cookies_mutex, cookies_path)
    }

    pub fn from_cookie_string(cookies_path: &Path, cookie_string: &str) -> Result<Self, Error> {
        let mut cookies = CookieStore::default();
        let url = url::Url::parse("https://nicovideo.jp/")?;
        for cookie in RawCookie::split_parse_encoded(cookie_string) {
            let mut cookie = cookie?.clone();
            cookie.set_path("/");
            cookie.set_domain("nicovideo.jp");
            cookie.set_secure(true);
            cookie.set_http_only(true);
            cookie.set_expires(OffsetDateTime::now_utc() + Duration::days(365));
            cookies.insert_raw(&cookie, &url).unwrap();
        }
        let cookies_mutex = CookieStoreMutex::new(cookies);

        Self::from_cookie_store(cookies_mutex, cookies_path)
    }

    pub fn from_cookie_store(store: CookieStoreMutex, cookies_path: &Path) -> Result<Self, Error> {
        let cookies_arc = Arc::new(store);

        Ok(NicoVideo {
            client: Arc::new(
                Client::builder()
                    .cookie_provider(Arc::clone(&cookies_arc))
                    .redirect(reqwest::redirect::Policy::none())
                    .build()
                    .unwrap(),
            ),
            cookies_path: cookies_path.to_owned(),
            cookies: cookies_arc,
        })
    }

    pub async fn is_login(&self) -> Result<bool, Error> {
        let res = self.get("https://www.nicovideo.jp/my").await?;
        Ok(res.status().as_u16() == 200)
    }

    pub async fn get_video_api_data(&self, video_id: &str) -> Result<Option<ApiData>, Error> {
        let video_url = format!("https://www.nicovideo.jp/watch/{}", video_id);
        let raw_html = self.get_raw_html(video_url.as_str()).await?;
        let html = Html::parse_fragment(raw_html.as_str());
        let selector = Selector::parse("meta[name=\"server-response\"]").unwrap();
        if let Some(selected) = html.select(&selector).next() {
            let elem = &selected.value();
            let api_data = elem.attr("content").unwrap();
            if crate::is_debug() {
                dbg!(&api_data);
            }

            let api_data: serde_json::Value = serde_json::from_str(api_data).unwrap();
            let status = api_data["meta"]["status"].as_i64().unwrap();

            if status != 200 {
                println!("Status: {}", status);
                return Ok(None);
            }

            let api_data = &api_data["data"]["response"];
            if api_data.get("$watchV4").is_some() {
                // ver. 4
                Ok(Some(ApiData::V4(
                    serde_json::from_value(api_data["$watchV4"]["data"].clone()).unwrap(),
                )))
            } else {
                // old
                Ok(Some(ApiData::Old(
                    serde_json::from_value(api_data.clone()).unwrap(),
                )))
            }
        } else {
            Ok(None)
        }
    }

    pub async fn get_comments(&self, api_data: &ApiData) -> Result<serde_json::Value, Error> {
        let comment = match api_data {
            ApiData::Old(x) => &x.comment,
            ApiData::V4(x) => &x.comment,
        };

        let comment = comment.as_ref().unwrap();
        let nv_comment = comment["nvComment"].clone();

        let req = json! {{
            "additionals": {},
            "params": {
                "targets": nv_comment["params"]["targets"],
                "language": "ja-jp"
            },
            "threadKey": nv_comment["threadKey"],
        }};
        let req_json_str = serde_json::to_string(&req).unwrap();
        let url = format!("{}/v1/threads", nv_comment["server"].as_str().unwrap());

        if crate::is_debug() {
            println!("[+] Comment Server: {}", url);
        }

        let res = self
            .client
            .post(url)
            .header(REFERER, "https://www.nicovideo.jp")
            .header(ORIGIN, "https://www.nicovideo.jp")
            .header(USER_AGENT, UA_STRING)
            .header(CONTENT_TYPE, "application/json")
            .header("X-Frontend-Id", "6")
            .header("X-Frontend-Version", "0")
            .header("X-NicoNico-Language", "ja-jp")
            .body(req_json_str)
            .send()
            .await?
            .text()
            .await?;

        let res: serde_json::Value = serde_json::from_str(&res)?;
        Ok(res)
    }

    pub async fn get_series(&self, series_id: &str) -> Result<crate::series::Series, Error> {
        let mut page = 1;
        let mut items = vec![];
        loop {
            let json = self.get_series_impl(series_id, page).await?;
            let total = json["data"]["totalCount"].as_i64().unwrap();
            json["data"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .for_each(|x| items.push(x["meta"]["id"].as_str().unwrap().to_string()));
            if total < page * 100 {
                return Ok(crate::series::Series {
                    id: str::parse(series_id).unwrap(),
                    owner: str::parse(json["data"]["detail"]["owner"]["id"].as_str().unwrap())
                        .unwrap(),
                    owner_name: json["data"]["detail"]["owner"]["user"]["nickname"]
                        .as_str()
                        .unwrap()
                        .to_string(),
                    title: json["data"]["detail"]["title"]
                        .as_str()
                        .unwrap()
                        .to_string(),
                    description: json["data"]["detail"]["description"]
                        .as_str()
                        .unwrap()
                        .to_string(),
                    decorated_description_html: json["data"]["detail"]["decoratedDescriptionHtml"]
                        .as_str()
                        .unwrap()
                        .to_string(),
                    thumbnail_url: json["data"]["detail"]["thumbnailUrl"]
                        .as_str()
                        .unwrap()
                        .to_string(),
                    is_listed: json["data"]["detail"]["isListed"].as_bool().unwrap(),
                    created_at: json["data"]["detail"]["createdAt"]
                        .as_str()
                        .unwrap()
                        .to_string(),
                    updated_at: json["data"]["detail"]["updatedAt"]
                        .as_str()
                        .unwrap()
                        .to_string(),
                    items,
                });
            }
            page += 1;
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
    }

    async fn get_series_impl(
        &self,
        series_id: &str,
        page: i64,
    ) -> Result<serde_json::Value, Error> {
        let api_url = format!(
            "https://nvapi.nicovideo.jp/v2/series/{}?page={}&sensitiveContents=mask&pageSize=100",
            series_id, page
        );
        let res = self
            .client
            .get(&api_url)
            .header(REFERER, "https://www.nicovideo.jp")
            .header(ORIGIN, "https://www.nicovideo.jp")
            .header(USER_AGENT, UA_STRING)
            .header("X-Frontend-Id", "6")
            .header("X-Frontend-Version", "0")
            .header("X-NicoNico-Language", "ja-jp")
            .send()
            .await?
            .text()
            .await?;
        let json: serde_json::Value = serde_json::from_str(res.as_str())?;
        if crate::is_debug() {
            dbg!(api_url);
            dbg!(&json);
        }
        let status_code = json["meta"]["status"].as_i64().unwrap_or(-1);
        if status_code != 200 {
            println!(
                "Error: Series API didn't return correctly result (expected: 200, actual: {status_code})"
            );
            return Err(Error::DownloadError);
        }
        Ok(json)
    }

    pub async fn update_hls_cookie(
        &self,
        api_data: &ApiData,
        video_id: &str,
    ) -> Result<String, Error> {
        let action_track_id = api_data.watch_track_id();
        let url = format!(
            "https://nvapi.nicovideo.jp/v1/watch/{}/access-rights/hls?actionTrackId={}",
            video_id, action_track_id
        );
        let id_video_domand = {
            let mut videos = api_data.videos();
            videos.sort_by_key(|x| x.quality_level);
            videos.iter().rfind(|x| x.is_available).unwrap().id.clone()
        };
        let id_audio_domand = {
            let mut audios = api_data.audios().clone();
            audios.sort_by_key(|x| x.quality_level);
            audios.iter().rfind(|x| x.is_available).unwrap().id.clone()
        };
        let req_json = json! {{
            "outputs": [
            [id_video_domand, id_audio_domand]
            ]
        }};
        let req_json_str = serde_json::to_string(&req_json).unwrap();
        let res = self
            .client
            .post(url)
            .header(REFERER, "https://www.nicovideo.jp")
            .header(ORIGIN, "https://www.nicovideo.jp")
            .header(USER_AGENT, UA_STRING)
            .header(CONTENT_TYPE, "application/json")
            .header("X-Request-With", "https://www.nicovideo.jp")
            .header("X-Access-Right-Key", api_data.access_right_key())
            .header("X-Frontend-Id", "6")
            .header("X-Frontend-Version", "0")
            .header("X-NicoNico-Language", "ja-jp")
            .body(req_json_str)
            .send()
            .await?
            .text()
            .await?;
        let res: serde_json::Value = serde_json::from_str(&res)?;
        Ok(res["data"]["contentUrl"].as_str().unwrap().to_string())
    }

    pub(crate) fn save_cookie(&self) -> Result<(), io::Error> {
        let mut writer = File::create(self.cookies_path.as_path()).map(BufWriter::new)?;
        let store = self.cookies.lock().unwrap();
        store.save_json(&mut writer).unwrap();
        Ok(())
    }

    async fn get(&self, url: &str) -> Result<Response, Error> {
        let res = self
            .client
            .get(url)
            .header(REFERER, "https://www.nicovideo.jp")
            .header(ORIGIN, "https://www.nicovideo.jp")
            .header(USER_AGENT, UA_STRING)
            .send()
            .await?;
        Ok(res)
    }

    async fn get_raw_html(&self, url: &str) -> Result<String, Error> {
        let raw_html = self.get(url).await?.text().await?;
        Ok(raw_html)
    }

    pub fn get_downloader(&self) -> NicoVideoDownloader {
        NicoVideoDownloader::new(self.client.clone())
    }

    pub fn get_seiga_downloader(&self) -> SeigaDownloader {
        SeigaDownloader::new(self.client.clone(), self.cookies.clone())
    }
}
