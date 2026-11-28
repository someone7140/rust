use serde::de::DeserializeOwned;
use std::{
    error::Error,
    fs::{self, File},
    path::PathBuf,
};

pub fn read_csv<T>(
    file_item_no: &str,
    csv_dir: &str,
) -> Result<csv::DeserializeRecordsIntoIter<File, T>, Box<dyn Error>>
where
    T: DeserializeOwned,
{
    // 指定した項番のファイルのフルパスを取得
    let mut matches: Vec<PathBuf> = fs::read_dir(csv_dir)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|path| {
            path.is_file()
                && path.extension().is_some_and(|ext| ext == "csv")
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(&format!("{file_item_no}_")))
        })
        .collect();
    if matches.len() != 1 {
        return Err(format!(
            "CSVファイルが一意に特定できません: type={file_item_no}, matches={}",
            matches.len()
        )
        .into());
    }

    // CSVから指定した型のIteratorに変換して返す
    let reader = csv::Reader::from_path(matches.remove(0))?;
    Ok(reader.into_deserialize::<T>())
}

/// 法令IDの先頭3桁（元号コード＋元号年）から西暦を算出する
pub fn parse_law_year(law_id: &str) -> Option<i32> {
    let prefix = law_id.get(..3)?;
    if !prefix.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    let era = prefix.as_bytes()[0];
    let era_year = prefix[1..].parse::<i32>().ok()?;
    if era_year == 0 {
        return None;
    }

    let first_year = match era {
        b'1' => 1868, // 明治
        b'2' => 1912, // 大正
        b'3' => 1926, // 昭和
        b'4' => 1989, // 平成
        b'5' => 2019, // 令和
        _ => return None,
    };

    Some(first_year + era_year - 1)
}
