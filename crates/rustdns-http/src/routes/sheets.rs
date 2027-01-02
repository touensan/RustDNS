use super::*;
use axum::{
    extract::{Multipart, Request},
    http::header,
    response::{IntoResponse, Response},
};
use calamine::{Data, Reader, Xlsx};
use rustdns_auth::AuthService;
use rustdns_db::imports::ImportUserRow;
use std::{
    collections::{HashMap, HashSet},
    io::{Cursor, Read},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/system/user/importData", post(import))
        .route("/system/user/importTemplate", post(template))
        .route("/system/user/export", post(export))
        .route("/system/config/export", post(export))
        .route("/system/role/export", post(export))
        .route("/system/post/export", post(export))
        .route("/system/dict/type/export", post(export))
        .route("/system/dict/data/export", post(export))
        .route("/monitor/logininfor/export", post(export))
        .route("/monitor/operlog/export", post(export))
}
const HEAD: &[&str] = &[
    "部门编号",
    "登录名称",
    "用户名称",
    "用户邮箱",
    "手机号码",
    "用户性别",
    "账号状态",
];
fn file(bytes: Vec<u8>) -> Response {
    (
        [
            (
                header::CONTENT_TYPE,
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            ),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=export.xlsx",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        bytes,
    )
        .into_response()
}
async fn template(RequireAuth(_): RequireAuth) -> Response {
    file(jobs::sheet_bytes(HEAD, &[]))
}
fn is_exportable_config(key: &str) -> bool {
    matches!(
        key,
        "sys.account.captchaEnabled"
            | "sys.account.registerUser"
            | "sys.account.initPasswordModify"
            | "sys.account.passwordValidateDays"
            | "sys.index.skinName"
            | "sys.index.sideTheme"
            | "sys.index.menuStyle"
            | "sys.index.ignoreFooter"
    )
}

async fn export(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    req: Request,
) -> Result<Response, ApiError> {
    let path = req
        .uri()
        .path()
        .trim_start_matches("/prod-api")
        .trim_end_matches("/export")
        .to_owned();
    let key = match path.as_str() {
        "/system/user" => "system:user",
        "/system/post" => "system:post",
        "/system/config" => "system:config",
        "/system/role" => "system:role",
        "/system/dict/type" | "/system/dict/data" => "system:dict",
        "/monitor/logininfor" => "monitor:logininfor",
        "/monitor/operlog" => "monitor:operlog",
        _ => return Err(bad().into()),
    };
    require_perm(&a, &format!("{key}:export"))?;
    if path != "/system/user" {
        platform(&a)?;
    }
    let mut args: HashMap<String, String> =
        url::form_urlencoded::parse(req.uri().query().unwrap_or("").as_bytes())
            .into_owned()
            .collect();
    let body = axum::body::to_bytes(req.into_body(), 65536)
        .await
        .map_err(|_| bad())?;
    args.extend(url::form_urlencoded::parse(&body).into_owned());
    let q = |k: &str| args.get(k).filter(|v| !v.is_empty()).cloned();
    let mut page = PageQuery {
        page_size: 200,
        ..Default::default()
    };
    let mut rows = Vec::new();
    let columns = loop {
        macro_rules! batch {
            ($columns:expr, $result:expr) => {{
                let (items, total) = $result?;
                if total > 10_000 {
                    return Err(AppError::BadRequest("导出超过一万行，请缩小范围".into()).into());
                }
                let n = items.len();
                for item in items {
                    let mut v = json!(item);
                    if path == "/system/config" {
                        let k = v["configKey"].as_str().unwrap_or("");
                        if !is_exportable_config(k) {
                            v["configValue"] = json!("***");
                        }
                    }
                    rows.push(v);
                }
                if n == 0 || page.page_num * page.page_size >= total {
                    break &$columns[..];
                }
                page.page_num += 1;
            }};
        }
        match path.as_str() {
            "/system/user" => batch!(
                [
                    "userId",
                    "deptId",
                    "userName",
                    "nickName",
                    "email",
                    "phonenumber",
                    "sex",
                    "status",
                    "loginIp",
                    "loginDate"
                ],
                s.billing
                    .as_deref()
                    .ok_or_else(missing)?
                    .list_users_for_perm(
                        &a,
                        "system:user:export",
                        &UserQuery {
                            user_name: q("userName"),
                            phonenumber: q("phonenumber"),
                            status: q("status"),
                            dept_id: q("deptId")
                                .map(|v| v.parse())
                                .transpose()
                                .map_err(|_| bad())?,
                            begin_time: q("params[beginTime]"),
                            end_time: q("params[endTime]")
                        },
                        &page
                    )
                    .await
            ),
            "/system/role" => batch!(
                [
                    "roleId",
                    "roleName",
                    "roleKey",
                    "roleSort",
                    "dataScope",
                    "status",
                    "createTime"
                ],
                s.system
                    .list_roles(
                        &a,
                        &RoleQuery {
                            role_name: q("roleName"),
                            role_key: q("roleKey"),
                            status: q("status"),
                            begin_time: q("params[beginTime]"),
                            end_time: q("params[endTime]")
                        },
                        &page
                    )
                    .await
            ),
            "/system/post" => batch!(
                [
                    "postId",
                    "postCode",
                    "postName",
                    "postSort",
                    "status",
                    "createTime"
                ],
                s.billing
                    .as_deref()
                    .ok_or_else(missing)?
                    .org_list_posts_filtered(
                        &a,
                        q("postName").as_deref(),
                        q("postCode").as_deref(),
                        q("status").as_deref(),
                        &page
                    )
                    .await
            ),
            "/system/config" => batch!(
                [
                    "configId",
                    "configName",
                    "configKey",
                    "configValue",
                    "configType",
                    "createTime"
                ],
                s.system
                    .list_configs(
                        &ConfigQuery {
                            config_name: q("configName"),
                            config_key: q("configKey"),
                            config_type: q("configType"),
                            begin_time: q("params[beginTime]"),
                            end_time: q("params[endTime]")
                        },
                        &page
                    )
                    .await
            ),
            "/system/dict/type" => batch!(
                ["dictId", "dictName", "dictType", "status", "createTime"],
                s.system
                    .list_dict_types(
                        &DictTypeQuery {
                            dict_name: q("dictName"),
                            dict_type: q("dictType"),
                            status: q("status"),
                            begin_time: q("params[beginTime]"),
                            end_time: q("params[endTime]")
                        },
                        &page
                    )
                    .await
            ),
            "/system/dict/data" => batch!(
                [
                    "dictCode",
                    "dictSort",
                    "dictLabel",
                    "dictValue",
                    "dictType",
                    "isDefault",
                    "status"
                ],
                s.system
                    .list_dict_data(
                        &DictDataQuery {
                            dict_label: q("dictLabel"),
                            dict_type: q("dictType"),
                            status: q("status")
                        },
                        &page
                    )
                    .await
            ),
            "/monitor/logininfor" => batch!(
                [
                    "infoId",
                    "userName",
                    "ipaddr",
                    "loginLocation",
                    "browser",
                    "os",
                    "status",
                    "msg",
                    "loginTime"
                ],
                s.system
                    .list_login_infos(
                        &LoginInfoQuery {
                            ipaddr: q("ipaddr"),
                            user_name: q("userName"),
                            status: q("status"),
                            begin_time: q("params[beginTime]"),
                            end_time: q("params[endTime]")
                        },
                        &page
                    )
                    .await
            ),
            "/monitor/operlog" => batch!(
                [
                    "operId",
                    "title",
                    "businessType",
                    "method",
                    "requestMethod",
                    "operName",
                    "operUrl",
                    "operIp",
                    "status",
                    "operTime",
                    "costTime"
                ],
                s.system
                    .list_oper_logs(
                        &OperLogQuery {
                            title: q("title"),
                            oper_name: q("operName"),
                            business_type: q("businessType")
                                .map(|v| v.parse())
                                .transpose()
                                .map_err(|_| bad())?,
                            status: q("status")
                                .map(|v| v.parse())
                                .transpose()
                                .map_err(|_| bad())?,
                            begin_time: q("params[beginTime]"),
                            end_time: q("params[endTime]")
                        },
                        &page
                    )
                    .await
            ),
            _ => return Err(bad().into()),
        }
    };
    Ok(file(
        tokio::task::spawn_blocking(move || jobs::sheet_bytes(columns, &rows))
            .await
            .map_err(|_| bad())?,
    ))
}

const MAX_XLS_BYTES: usize = 2 * 1024 * 1024;
const MAX_IMPORT_ROWS: usize = 200;
const MAX_IMPORT_COLS: usize = 32;
const MAX_CELL_BYTES: usize = 512;
const MAX_SST_STRINGS: usize = 4096;
const MAX_SST_BYTES: usize = 512 * 1024;

fn le_u16(buf: &[u8], off: usize) -> AppResult<u16> {
    let b: [u8; 2] = buf
        .get(off..off + 2)
        .ok_or_else(bad)?
        .try_into()
        .map_err(|_| bad())?;
    Ok(u16::from_le_bytes(b))
}

fn le_u32(buf: &[u8], off: usize) -> AppResult<u32> {
    let b: [u8; 4] = buf
        .get(off..off + 4)
        .ok_or_else(bad)?
        .try_into()
        .map_err(|_| bad())?;
    Ok(u32::from_le_bytes(b))
}

fn read_fat_chain(
    raw: &[u8],
    fat: &[u32],
    start: u32,
    sector_size: usize,
    max_len: usize,
) -> AppResult<Vec<u8>> {
    let mut out = Vec::new();
    let mut visited = HashSet::new();
    let mut sec = start;
    while sec < 0xFFFF_FFFC {
        if !visited.insert(sec) {
            return Err(bad());
        }
        let off = (sec as usize)
            .checked_add(1)
            .and_then(|n| n.checked_mul(sector_size))
            .ok_or_else(bad)?;
        if off >= raw.len() {
            return Err(bad());
        }
        let end = off.saturating_add(sector_size).min(raw.len());
        out.extend_from_slice(&raw[off..end]);
        if out.len() > max_len.saturating_add(sector_size) {
            return Err(bad());
        }
        sec = *fat.get(sec as usize).ok_or_else(bad)?;
    }
    Ok(out)
}

fn read_mini_chain(
    container: &[u8],
    mini_fat: &[u32],
    start: u32,
    mini_size: usize,
    target_len: usize,
) -> AppResult<Vec<u8>> {
    let mut out = Vec::with_capacity(target_len);
    let mut visited = HashSet::new();
    let mut sec = start;
    while sec < 0xFFFF_FFFC && out.len() < target_len {
        if !visited.insert(sec) {
            return Err(bad());
        }
        let off = (sec as usize).checked_mul(mini_size).ok_or_else(bad)?;
        if off >= container.len() {
            return Err(bad());
        }
        let end = off.saturating_add(mini_size).min(container.len());
        out.extend_from_slice(&container[off..end]);
        sec = *mini_fat.get(sec as usize).ok_or_else(bad)?;
    }
    if out.len() < target_len {
        return Err(bad());
    }
    out.truncate(target_len);
    Ok(out)
}

fn decode_dir_name(entry: &[u8]) -> Option<String> {
    let name_bytes = usize::from(le_u16(entry, 64).ok()?);
    if name_bytes < 2 || name_bytes > 64 || name_bytes % 2 != 0 {
        return None;
    }
    let units: Vec<u16> = entry[..name_bytes]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&u| u != 0)
        .collect();
    String::from_utf16(&units).ok()
}

fn extract_biff8_workbook(raw: &[u8]) -> AppResult<Vec<u8>> {
    if raw.len() < 512 || raw.len() > MAX_XLS_BYTES {
        return Err(bad());
    }
    if &raw[..8] != b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1" || le_u16(raw, 28)? != 0xFFFE {
        return Err(bad());
    }
    let sector_shift = le_u16(raw, 30)?;
    if sector_shift != 9 && sector_shift != 12 {
        return Err(bad());
    }
    let sector_size = 1usize << sector_shift;
    let mini_shift = le_u16(raw, 32)?;
    if mini_shift < 4 || mini_shift > sector_shift {
        return Err(bad());
    }
    let mini_size = 1usize << mini_shift;
    let num_fat_sectors = le_u32(raw, 44)? as usize;
    if num_fat_sectors == 0 || num_fat_sectors > 109 {
        return Err(bad());
    }
    let dir_start = le_u32(raw, 48)?;
    let mini_cutoff = le_u32(raw, 56)? as usize;
    if mini_cutoff > 65_536 {
        return Err(bad());
    }
    let mini_fat_start = le_u32(raw, 60)?;
    let num_mini_fat = le_u32(raw, 64)? as usize;
    let num_difat = le_u32(raw, 72)?;
    if num_difat > 0 || num_mini_fat > 256 {
        return Err(bad());
    }
    let mut fat = Vec::with_capacity(num_fat_sectors * (sector_size / 4));
    for i in 0..num_fat_sectors {
        let sec = le_u32(raw, 76 + i * 4)?;
        if sec >= 0xFFFF_FFFC {
            return Err(bad());
        }
        let off = (sec as usize)
            .checked_add(1)
            .and_then(|n| n.checked_mul(sector_size))
            .ok_or_else(bad)?;
        let slice = raw.get(off..off + sector_size).ok_or_else(bad)?;
        for chunk in slice.chunks_exact(4) {
            fat.push(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
    }
    let dir_bytes = read_fat_chain(raw, &fat, dir_start, sector_size, 512 * 1024)?;
    let mut root_entry: Option<(u32, usize)> = None;
    let mut workbook_entry: Option<(u32, usize)> = None;
    for (idx, entry) in dir_bytes.chunks_exact(128).enumerate() {
        let obj_type = entry[66];
        let start = le_u32(entry, 116)?;
        let size = if sector_size == 512 {
            le_u32(entry, 120)? as usize
        } else {
            let full = u64::from(le_u32(entry, 120)?) | (u64::from(le_u32(entry, 124)?) << 32);
            if full > MAX_XLS_BYTES as u64 {
                return Err(bad());
            }
            full as usize
        };
        if idx == 0 {
            if obj_type != 5 {
                return Err(bad());
            }
            root_entry = Some((start, size));
        } else if obj_type == 2 {
            if let Some(name) = decode_dir_name(entry)
                && (name.eq_ignore_ascii_case("workbook") || name.eq_ignore_ascii_case("book"))
            {
                if workbook_entry.is_some() {
                    return Err(bad());
                }
                workbook_entry = Some((start, size));
            }
        }
    }
    let (wb_start, wb_size) = workbook_entry.ok_or_else(bad)?;
    if wb_size == 0 || wb_size > MAX_XLS_BYTES {
        return Err(bad());
    }
    if wb_size < mini_cutoff {
        let (root_start, root_size) = root_entry.ok_or_else(bad)?;
        if num_mini_fat == 0 || mini_fat_start >= 0xFFFF_FFFC || root_size > MAX_XLS_BYTES {
            return Err(bad());
        }
        let mfat_raw = read_fat_chain(
            raw,
            &fat,
            mini_fat_start,
            sector_size,
            (num_mini_fat * sector_size).min(512 * 1024),
        )?;
        let mini_fat: Vec<u32> = mfat_raw
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        let mut container = read_fat_chain(raw, &fat, root_start, sector_size, MAX_XLS_BYTES)?;
        if container.len() < root_size {
            return Err(bad());
        }
        container.truncate(root_size);
        read_mini_chain(&container, &mini_fat, wb_start, mini_size, wb_size)
    } else {
        let mut data = read_fat_chain(raw, &fat, wb_start, sector_size, MAX_XLS_BYTES)?;
        if data.len() < wb_size {
            return Err(bad());
        }
        data.truncate(wb_size);
        Ok(data)
    }
}

fn decode_rk(rk: u32) -> f64 {
    let v = if (rk & 0x02) != 0 {
        ((rk as i32) >> 2) as f64
    } else {
        f64::from_bits(u64::from(rk & 0xFFFF_FFFC) << 32)
    };
    if (rk & 0x01) != 0 { v / 100.0 } else { v }
}

fn format_number(n: f64) -> AppResult<String> {
    if !n.is_finite() {
        return Err(bad());
    }
    if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        Ok((n as i64).to_string())
    } else {
        Ok(n.to_string())
    }
}

fn decode_biff8_inline_string(buf: &[u8]) -> AppResult<String> {
    let char_count = usize::from(le_u16(buf, 0)?);
    if char_count > MAX_CELL_BYTES {
        return Err(bad());
    }
    let flags = *buf.get(2).ok_or_else(bad)?;
    let mut pos = 3usize;
    if (flags & 0x08) != 0 {
        pos += 2;
    }
    if (flags & 0x04) != 0 {
        pos += 4;
    }
    if (flags & 0x01) != 0 {
        let byte_len = char_count.checked_mul(2).ok_or_else(bad)?;
        let slice = buf.get(pos..pos + byte_len).ok_or_else(bad)?;
        let units: Vec<u16> = slice
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let s = String::from_utf16(&units).map_err(|_| bad())?;
        if s.len() > MAX_CELL_BYTES {
            return Err(bad());
        }
        Ok(s)
    } else {
        let slice = buf.get(pos..pos + char_count).ok_or_else(bad)?;
        let s: String = slice.iter().map(|&b| char::from(b)).collect();
        if s.len() > MAX_CELL_BYTES {
            return Err(bad());
        }
        Ok(s)
    }
}

struct SstCursor<'a> {
    chunks: Vec<&'a [u8]>,
    ci: usize,
    off: usize,
}

impl<'a> SstCursor<'a> {
    fn advance_chunk(&mut self) -> AppResult<()> {
        self.ci += 1;
        self.off = 0;
        if self.ci >= self.chunks.len() {
            return Err(bad());
        }
        Ok(())
    }

    fn read_byte(&mut self) -> AppResult<u8> {
        while self.ci < self.chunks.len() && self.off >= self.chunks[self.ci].len() {
            self.advance_chunk()?;
        }
        let b = *self.chunks.get(self.ci).and_then(|c| c.get(self.off)).ok_or_else(bad)?;
        self.off += 1;
        Ok(b)
    }

    fn read_u16(&mut self) -> AppResult<u16> {
        let a = self.read_byte()?;
        let b = self.read_byte()?;
        Ok(u16::from_le_bytes([a, b]))
    }

    fn read_u32(&mut self) -> AppResult<u32> {
        let a = self.read_byte()?;
        let b = self.read_byte()?;
        let c = self.read_byte()?;
        let d = self.read_byte()?;
        Ok(u32::from_le_bytes([a, b, c, d]))
    }

    fn skip(&mut self, mut n: usize) -> AppResult<()> {
        while n > 0 {
            while self.ci < self.chunks.len() && self.off >= self.chunks[self.ci].len() {
                self.advance_chunk()?;
            }
            let avail = self.chunks[self.ci].len() - self.off;
            let step = avail.min(n);
            self.off += step;
            n -= step;
        }
        Ok(())
    }

    fn read_sst_string(&mut self, total_bytes: &mut usize) -> AppResult<String> {
        let char_count = usize::from(self.read_u16()?);
        if char_count > 2048 {
            return Err(bad());
        }
        let flags = self.read_byte()?;
        let mut is_utf16 = (flags & 0x01) != 0;
        let rt_runs = if (flags & 0x08) != 0 {
            usize::from(self.read_u16()?)
        } else {
            0
        };
        let ext_bytes = if (flags & 0x04) != 0 {
            self.read_u32()? as usize
        } else {
            0
        };
        let mut out = String::new();
        let mut left = char_count;
        while left > 0 {
            if self.off >= self.chunks[self.ci].len() {
                self.advance_chunk()?;
                let cont_flags = self.read_byte()?;
                is_utf16 = (cont_flags & 0x01) != 0;
            }
            let avail = self.chunks[self.ci].len() - self.off;
            if is_utf16 {
                let chars = (avail / 2).min(left);
                if chars == 0 {
                    return Err(bad());
                }
                let slice = &self.chunks[self.ci][self.off..self.off + chars * 2];
                let units: Vec<u16> = slice
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect();
                out.push_str(&String::from_utf16(&units).map_err(|_| bad())?);
                self.off += chars * 2;
                left -= chars;
            } else {
                let chars = avail.min(left);
                let slice = &self.chunks[self.ci][self.off..self.off + chars];
                for &b in slice {
                    out.push(char::from(b));
                }
                self.off += chars;
                left -= chars;
            }
            if out.len() > 2048 {
                return Err(bad());
            }
        }
        *total_bytes = total_bytes.checked_add(out.len()).ok_or_else(bad)?;
        if *total_bytes > MAX_SST_BYTES {
            return Err(bad());
        }
        let meta_skip = rt_runs
            .checked_mul(4)
            .and_then(|v| v.checked_add(ext_bytes))
            .ok_or_else(bad)?;
        if meta_skip > MAX_XLS_BYTES {
            return Err(bad());
        }
        self.skip(meta_skip)?;
        Ok(out)
    }
}

fn set_cell(rows: &mut Vec<Vec<String>>, r: usize, c: usize, val: &str) -> AppResult<()> {
    if r > MAX_IMPORT_ROWS || c >= MAX_IMPORT_COLS || val.len() > MAX_CELL_BYTES {
        return Err(bad());
    }
    if rows.len() <= r {
        rows.resize_with(r + 1, || vec![String::new(); MAX_IMPORT_COLS]);
    }
    rows[r][c] = val.trim().to_owned();
    Ok(())
}

// Single-pass, strictly memory-bounded BIFF8 Sheet-0 parser. Eliminates
// calamine::Xls dense allocation across hidden/sparse sheets and guarantees
// zero parser differential.
fn parse_biff8_xls(raw: &[u8]) -> AppResult<Vec<Vec<String>>> {
    let wb = extract_biff8_workbook(raw)?;
    let mut pos = 0usize;
    let mut records = 0usize;
    let mut saw_global_bof = false;
    let mut saw_global_eof = false;
    let mut saw_sst = false;
    let mut sst: Vec<String> = Vec::new();
    let mut sheet_count = 0usize;
    let mut first_sheet_offset: Option<usize> = None;

    while pos + 4 <= wb.len() {
        records += 1;
        if records > 16_384 {
            return Err(bad());
        }
        let rec_id = le_u16(&wb, pos)?;
        let rec_len = usize::from(le_u16(&wb, pos + 2)?);
        pos += 4;
        if pos + rec_len > wb.len() {
            return Err(bad());
        }
        let payload = &wb[pos..pos + rec_len];
        pos += rec_len;
        if !saw_global_bof {
            if !matches!(rec_id, 0x0809 | 0x0409 | 0x0209 | 0x0009)
                || payload.len() < 4
                || le_u16(payload, 2)? != 0x0005
            {
                return Err(bad());
            }
            saw_global_bof = true;
            continue;
        }
        match rec_id {
            0x0809 | 0x0409 | 0x0209 | 0x0009 => return Err(bad()), // unexpected nested/next BOF before globals EOF
            0x002F => return Err(bad()), // FILEPASS (encrypted)
            0x0085 => {
                if payload.len() < 8 || sheet_count >= 16 {
                    return Err(bad());
                }
                sheet_count += 1;
                let off = le_u32(payload, 0)? as usize;
                let visibility = payload[4];
                let sheet_type = payload[5];
                // Select only the first visible worksheet (0x00 = visible, 0x00 = worksheet).
                if visibility == 0x00 && sheet_type == 0x00 && first_sheet_offset.is_none() {
                    first_sheet_offset = Some(off);
                }
            }
            0x00FC => {
                if saw_sst || payload.len() < 8 {
                    return Err(bad());
                }
                saw_sst = true;
                let unique = le_u32(payload, 4)? as usize;
                if unique > MAX_SST_STRINGS {
                    return Err(bad());
                }
                let mut chunks = vec![&payload[8..]];
                let mut raw_sst_bytes = payload.len();
                let mut cont_count = 0usize;
                while pos + 4 <= wb.len() && le_u16(&wb, pos)? == 0x003C {
                    cont_count += 1;
                    if cont_count > 512 {
                        return Err(bad());
                    }
                    let clen = usize::from(le_u16(&wb, pos + 2)?);
                    pos += 4;
                    if pos + clen > wb.len() {
                        return Err(bad());
                    }
                    raw_sst_bytes = raw_sst_bytes.checked_add(clen).ok_or_else(bad)?;
                    if raw_sst_bytes > 1024 * 1024 {
                        return Err(bad());
                    }
                    chunks.push(&wb[pos..pos + clen]);
                    pos += clen;
                }
                let mut cursor = SstCursor {
                    chunks,
                    ci: 0,
                    off: 0,
                };
                let mut total_bytes = 0usize;
                sst.reserve(unique);
                for _ in 0..unique {
                    sst.push(cursor.read_sst_string(&mut total_bytes)?);
                }
            }
            0x000A => {
                if rec_len != 0 {
                    return Err(bad());
                }
                saw_global_eof = true;
                break;
            }
            _ => {}
        }
    }
    if !saw_global_bof || !saw_global_eof {
        return Err(bad());
    }

    let mut spos = first_sheet_offset.ok_or_else(bad)?;
    if spos < pos || spos + 4 > wb.len() {
        return Err(bad());
    }
    let mut rows = Vec::<Vec<String>>::new();
    let mut saw_sheet_bof = false;
    let mut saw_sheet_eof = false;
    let mut pending_formula_str: Option<(usize, usize)> = None;
    let mut srec = 0usize;

    while spos + 4 <= wb.len() {
        srec += 1;
        if srec > 16_384 {
            return Err(bad());
        }
        let rec_id = le_u16(&wb, spos)?;
        let rec_len = usize::from(le_u16(&wb, spos + 2)?);
        spos += 4;
        if spos + rec_len > wb.len() {
            return Err(bad());
        }
        let payload = &wb[spos..spos + rec_len];
        spos += rec_len;
        if !saw_sheet_bof {
            if !matches!(rec_id, 0x0809 | 0x0409 | 0x0209 | 0x0009)
                || payload.len() < 4
                || le_u16(payload, 2)? != 0x0010
            {
                return Err(bad());
            }
            saw_sheet_bof = true;
            continue;
        }
        if !matches!(rec_id, 0x0207 | 0x04BC | 0x0221) {
            pending_formula_str = None;
        }
        match rec_id {
            0x0809 | 0x0409 | 0x0209 | 0x0009 => return Err(bad()), // unexpected BOF before sheet EOF
            0x000A => {
                if rec_len != 0 {
                    return Err(bad());
                }
                saw_sheet_eof = true;
                break;
            }
            0x0200 => {
                let (r1, r2, c1, c2) = if payload.len() >= 14 {
                    (
                        le_u32(payload, 0)?,
                        le_u32(payload, 4)?,
                        u32::from(le_u16(payload, 8)?),
                        u32::from(le_u16(payload, 10)?),
                    )
                } else if payload.len() == 10 {
                    (
                        u32::from(le_u16(payload, 0)?),
                        u32::from(le_u16(payload, 2)?),
                        u32::from(le_u16(payload, 4)?),
                        u32::from(le_u16(payload, 6)?),
                    )
                } else {
                    return Err(bad());
                };
                if r1 > r2
                    || c1 > c2
                    || r2 > (MAX_IMPORT_ROWS as u32 + 1)
                    || c2 > MAX_IMPORT_COLS as u32
                {
                    return Err(bad());
                }
            }
            0x0208 => {
                if payload.len() < 2 || usize::from(le_u16(payload, 0)?) > MAX_IMPORT_ROWS {
                    return Err(bad());
                }
            }
            0x00FD => {
                if payload.len() < 10 {
                    return Err(bad());
                }
                let r = usize::from(le_u16(payload, 0)?);
                let c = usize::from(le_u16(payload, 2)?);
                let idx = le_u32(payload, 6)? as usize;
                let text = sst.get(idx).ok_or_else(bad)?;
                set_cell(&mut rows, r, c, text)?;
            }
            0x0204 | 0x00D6 => {
                if payload.len() < 9 {
                    return Err(bad());
                }
                let r = usize::from(le_u16(payload, 0)?);
                let c = usize::from(le_u16(payload, 2)?);
                let text = decode_biff8_inline_string(&payload[6..])?;
                set_cell(&mut rows, r, c, &text)?;
            }
            0x027E => {
                if payload.len() < 10 {
                    return Err(bad());
                }
                let r = usize::from(le_u16(payload, 0)?);
                let c = usize::from(le_u16(payload, 2)?);
                let val = format_number(decode_rk(le_u32(payload, 6)?))?;
                set_cell(&mut rows, r, c, &val)?;
            }
            0x00BD => {
                if payload.len() < 12 {
                    return Err(bad());
                }
                let r = usize::from(le_u16(payload, 0)?);
                let c1 = usize::from(le_u16(payload, 2)?);
                let c2 = usize::from(le_u16(payload, payload.len() - 2)?);
                if r > MAX_IMPORT_ROWS || c1 > c2 || c2 >= MAX_IMPORT_COLS {
                    return Err(bad());
                }
                let count = c2 - c1 + 1;
                if payload.len() != 4 + count * 6 + 2 {
                    return Err(bad());
                }
                for i in 0..count {
                    let rk = le_u32(payload, 4 + i * 6 + 2)?;
                    let val = format_number(decode_rk(rk))?;
                    set_cell(&mut rows, r, c1 + i, &val)?;
                }
            }
            0x0203 => {
                if payload.len() < 14 {
                    return Err(bad());
                }
                let r = usize::from(le_u16(payload, 0)?);
                let c = usize::from(le_u16(payload, 2)?);
                let num = f64::from_le_bytes(payload[6..14].try_into().map_err(|_| bad())?);
                let val = format_number(num)?;
                set_cell(&mut rows, r, c, &val)?;
            }
            0x0205 => {
                if payload.len() < 8 {
                    return Err(bad());
                }
                let r = usize::from(le_u16(payload, 0)?);
                let c = usize::from(le_u16(payload, 2)?);
                if r > MAX_IMPORT_ROWS || c >= MAX_IMPORT_COLS {
                    return Err(bad());
                }
                if payload[7] == 0 {
                    set_cell(&mut rows, r, c, if payload[6] != 0 { "TRUE" } else { "FALSE" })?;
                }
            }
            0x0006 => {
                if payload.len() < 20 {
                    return Err(bad());
                }
                let r = usize::from(le_u16(payload, 0)?);
                let c = usize::from(le_u16(payload, 2)?);
                if r > MAX_IMPORT_ROWS || c >= MAX_IMPORT_COLS {
                    return Err(bad());
                }
                if payload[12] == 0xFF && payload[13] == 0xFF {
                    match payload[6] {
                        0 => pending_formula_str = Some((r, c)),
                        1 => set_cell(&mut rows, r, c, if payload[8] != 0 { "TRUE" } else { "FALSE" })?,
                        _ => {}
                    }
                } else {
                    let num = f64::from_le_bytes(payload[6..14].try_into().map_err(|_| bad())?);
                    let val = format_number(num)?;
                    set_cell(&mut rows, r, c, &val)?;
                }
            }
            0x0207 => {
                if let Some((r, c)) = pending_formula_str.take() {
                    let text = decode_biff8_inline_string(payload)?;
                    set_cell(&mut rows, r, c, &text)?;
                }
            }
            0x0201 => {
                if payload.len() < 4
                    || usize::from(le_u16(payload, 0)?) > MAX_IMPORT_ROWS
                    || usize::from(le_u16(payload, 2)?) >= MAX_IMPORT_COLS
                {
                    return Err(bad());
                }
            }
            0x00BE => {
                if payload.len() < 6 {
                    return Err(bad());
                }
                let r = usize::from(le_u16(payload, 0)?);
                let c1 = usize::from(le_u16(payload, 2)?);
                let c2 = usize::from(le_u16(payload, payload.len() - 2)?);
                if r > MAX_IMPORT_ROWS || c1 > c2 || c2 >= MAX_IMPORT_COLS {
                    return Err(bad());
                }
            }
            _ => {}
        }
    }
    if !saw_sheet_bof || !saw_sheet_eof {
        return Err(bad());
    }
    Ok(rows)
}

fn read_sheet(raw: &[u8]) -> AppResult<Vec<Vec<String>>> {
    let mut rows = if raw.starts_with(b"PK") {
        let mut out = Vec::<Vec<String>>::new();
        let mut zip = zip::ZipArchive::new(Cursor::new(raw)).map_err(|_| bad())?;
        if zip.len() > 256 {
            return Err(bad());
        }
        let mut left = 12 * 1024 * 1024u64;
        for i in 0..zip.len() {
            let entry = zip.by_index(i).map_err(|_| bad())?;
            if entry.size() > left {
                return Err(bad());
            }
            let bytes = std::io::copy(&mut entry.take(left + 1), &mut std::io::sink())
                .map_err(|_| bad())?;
            left = left.checked_sub(bytes).ok_or_else(bad)?;
        }
        let mut book = Xlsx::new(Cursor::new(raw)).map_err(|_| bad())?;
        let name = book.sheet_names().into_iter().next().ok_or_else(bad)?;
        let mut reader = book.worksheet_cells_reader(&name).map_err(|_| bad())?;
        while let Some(cell) = reader.next_cell().map_err(|_| bad())? {
            let (r, c) = cell.get_position();
            if r as usize > MAX_IMPORT_ROWS || c as usize >= MAX_IMPORT_COLS {
                return Err(bad());
            }
            let value = Data::from(cell.get_value().clone()).to_string();
            if value.len() > MAX_CELL_BYTES {
                return Err(bad());
            }
            set_cell(&mut out, r as usize, c as usize, &value)?;
        }
        out
    } else {
        parse_biff8_xls(raw)?
    };
    rows.retain(|r| r.iter().any(|x| !x.is_empty()));
    if rows.len() < 2 || rows.len() > MAX_IMPORT_ROWS + 1 {
        return Err(bad());
    }
    Ok(rows)
}

fn parse_update_support<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    let raw = String::deserialize(d)?;
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "false" => Ok(false),
        "1" | "true" => Ok(true),
        _ => Err(serde::de::Error::custom("无效的 updateSupport 参数")),
    }
}

#[derive(Deserialize)]
struct Options {
    #[serde(
        default,
        rename = "updateSupport",
        deserialize_with = "parse_update_support"
    )]
    update: bool,
}
async fn import(
    State(s): Shared,
    RequireAuth(a): RequireAuth,
    Q(opts): Q<Options>,
    mut form: Multipart,
) -> Api {
    require_perm(&a, "system:user:import")?;
    platform(&a)?;
    // A workbook may require hundreds of BCrypt operations.
    static IMPORTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
    let _permit = IMPORTS
        .try_acquire()
        .map_err(|_| AppError::Conflict("用户导入正在进行".into()))?;
    let repo = s.billing.as_ref().ok_or_else(missing)?;
    let mut file = None;
    while let Some(field) = form.next_field().await.map_err(|_| bad())? {
        if field.name() != Some("file") || file.is_some() {
            return Err(bad().into());
        }
        file = Some(field.bytes().await.map_err(|_| bad())?);
    }
    let raw = file.ok_or_else(bad)?;
    let rows = tokio::task::spawn_blocking(move || read_sheet(&raw))
        .await
        .map_err(|_| bad())??;
    let headers = &rows[0];
    let aliases = [
        "deptId",
        "userName",
        "nickName",
        "email",
        "phonenumber",
        "sex",
        "status",
    ];
    let positions: Vec<_> = HEAD
        .iter()
        .zip(aliases)
        .map(|(cn, en)| headers.iter().position(|v| v == cn || v == en))
        .collect();
    if positions[1].is_none() || positions[2].is_none() {
        return Err(AppError::BadRequest("缺少登录名称或用户名称".into()).into());
    }
    let mut seen = HashSet::new();
    let mut commands = Vec::new();
    for row in &rows[1..] {
        let cell = |i: usize| {
            positions[i]
                .and_then(|idx| row.get(idx))
                .map(|v| v.trim())
                .filter(|v| !v.is_empty())
        };
        let name = cell(1).ok_or_else(bad)?;
        let nick = cell(2).ok_or_else(bad)?;
        AuthService::validate_username(name)?;
        if !seen.insert(name.to_lowercase())
            || nick.chars().count() > 30
            || nick.contains(['<', '>'])
        {
            return Err(bad().into());
        }
        let email = match cell(3) {
            Some(v) => {
                if v.len() > 50 {
                    return Err(bad().into());
                }
                AuthService::validate_email(v)?;
                Some(v.to_owned())
            }
            None => None,
        };
        let phonenumber = match cell(4) {
            Some(v) => {
                if v.len() > 11 || !v.chars().all(|c| c.is_ascii_digit()) {
                    return Err(bad().into());
                }
                Some(v.to_owned())
            }
            None => None,
        };
        let sex = match cell(5) {
            None => None,
            Some("男" | "0") => Some("0".to_owned()),
            Some("女" | "1") => Some("1".to_owned()),
            Some("未知" | "2") => Some("2".to_owned()),
            Some(_) => return Err(bad().into()),
        };
        let status = match cell(6) {
            None => None,
            Some("正常" | "0") => Some("0".to_owned()),
            Some("停用" | "1") => Some("1".to_owned()),
            Some(_) => return Err(bad().into()),
        };
        let dept_id = match cell(0) {
            None => None,
            Some(v) => Some(v.parse().map_err(|_| bad())?),
        };
        commands.push(ImportUserRow {
            dept_id,
            user_name: name.into(),
            nick_name: nick.into(),
            email,
            phonenumber,
            sex,
            status,
            password_hash: String::new(),
        });
    }
    // No common default password. Values outside BCrypt's safe 8..=72 byte
    // window fall back to per-account random passwords requiring reset.
    let default = s
        .system
        .get_config_value_by_key("sys.user.initPassword")
        .await?
        .filter(|v| (8..=72).contains(&v.len()));
    for c in &mut commands {
        c.password_hash = AuthService::hash_async(
            default
                .clone()
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
        )
        .await?;
    }
    let count = repo.import_accounts(&a, commands, opts.update).await?;
    let hint = if default.is_none() {
        "。新账号请先重置密码"
    } else {
        ""
    };
    Ok(Json(json!(AjaxResult::ok_msg(format!(
        "成功导入 {count} 条{hint}"
    )))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn biff_record(id: u16, payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(4 + payload.len());
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&(payload.len() as u16).to_le_bytes());
        out.extend_from_slice(payload);
        out
    }

    fn biff_label(row: u16, col: u16, text: &str) -> Vec<u8> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut p = Vec::with_capacity(9 + units.len() * 2);
        p.extend_from_slice(&row.to_le_bytes());
        p.extend_from_slice(&col.to_le_bytes());
        p.extend_from_slice(&0u16.to_le_bytes());
        p.extend_from_slice(&(units.len() as u16).to_le_bytes());
        p.push(1); // UTF-16LE
        for u in units {
            p.extend_from_slice(&u.to_le_bytes());
        }
        biff_record(0x0204, &p)
    }

    fn biff_number(row: u16, col: u16, value: f64) -> Vec<u8> {
        let mut p = Vec::with_capacity(14);
        p.extend_from_slice(&row.to_le_bytes());
        p.extend_from_slice(&col.to_le_bytes());
        p.extend_from_slice(&0u16.to_le_bytes());
        p.extend_from_slice(&value.to_le_bytes());
        biff_record(0x0203, &p)
    }

    fn build_biff8_xls(dim_rows: u32, dim_cols: u16, cell_records: &[Vec<u8>]) -> Vec<u8> {
        let mut bof_global = [0u8; 16];
        bof_global[0..2].copy_from_slice(&0x0600u16.to_le_bytes());
        bof_global[2..4].copy_from_slice(&0x0005u16.to_le_bytes());
        let mut bof_sheet = [0u8; 16];
        bof_sheet[0..2].copy_from_slice(&0x0600u16.to_le_bytes());
        bof_sheet[2..4].copy_from_slice(&0x0010u16.to_le_bytes());

        let mut globals = Vec::new();
        globals.extend_from_slice(&biff_record(0x0809, &bof_global));
        globals.extend_from_slice(&biff_record(0x0042, &1200u16.to_le_bytes()));
        let boundsheet_pos = globals.len();
        let mut bs = Vec::new();
        bs.extend_from_slice(&0u32.to_le_bytes());
        bs.extend_from_slice(&0u16.to_le_bytes());
        bs.push(5); // len("Users")
        bs.push(0); // compressed ASCII
        bs.extend_from_slice(b"Users");
        globals.extend_from_slice(&biff_record(0x0085, &bs));
        globals.extend_from_slice(&biff_record(0x000A, &[]));

        let sheet_offset = globals.len() as u32;
        globals[boundsheet_pos + 4..boundsheet_pos + 8]
            .copy_from_slice(&sheet_offset.to_le_bytes());

        let mut wb = globals;
        wb.extend_from_slice(&biff_record(0x0809, &bof_sheet));
        let mut dim = [0u8; 14];
        dim[4..8].copy_from_slice(&dim_rows.to_le_bytes());
        dim[10..12].copy_from_slice(&dim_cols.to_le_bytes());
        wb.extend_from_slice(&biff_record(0x0200, &dim));
        for rec in cell_records {
            wb.extend_from_slice(rec);
        }
        wb.extend_from_slice(&biff_record(0x000A, &[]));
        // Ensure >= 4096 bytes so regular FAT stores Workbook stream.
        if wb.len() < 4096 {
            wb.resize(4096, 0);
        }
        let wb_sectors = wb.len().div_ceil(512);
        let wb_padded_len = wb_sectors * 512;
        wb.resize(wb_padded_len, 0);

        let mut header = vec![0u8; 512];
        header[0..8].copy_from_slice(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1");
        header[24..26].copy_from_slice(&0x003Eu16.to_le_bytes());
        header[26..28].copy_from_slice(&0x0003u16.to_le_bytes());
        header[28..30].copy_from_slice(&0xFFFEu16.to_le_bytes());
        header[30..32].copy_from_slice(&9u16.to_le_bytes());
        header[32..34].copy_from_slice(&6u16.to_le_bytes());
        header[44..48].copy_from_slice(&1u32.to_le_bytes());
        header[48..52].copy_from_slice(&1u32.to_le_bytes());
        header[56..60].copy_from_slice(&4096u32.to_le_bytes());
        header[60..64].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
        header[68..72].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
        header[76..80].copy_from_slice(&0u32.to_le_bytes());
        for i in 1..109 {
            header[76 + i * 4..80 + i * 4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        }

        let mut fat = vec![0xFFu8; 512];
        fat[0..4].copy_from_slice(&0xFFFF_FFFDu32.to_le_bytes()); // FAT sector
        fat[4..8].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes()); // Dir sector
        for i in 0..wb_sectors {
            let next = if i + 1 < wb_sectors {
                (2 + i + 1) as u32
            } else {
                0xFFFF_FFFEu32
            };
            let idx = (2 + i) * 4;
            fat[idx..idx + 4].copy_from_slice(&next.to_le_bytes());
        }

        let mut dir = vec![0u8; 512];
        let write_entry = |slot: &mut [u8], name: &str, kind: u8, child: u32, start: u32, len: u32| {
            let units: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            for (i, u) in units.iter().enumerate() {
                slot[i * 2..i * 2 + 2].copy_from_slice(&u.to_le_bytes());
            }
            slot[64..66].copy_from_slice(&((units.len() * 2) as u16).to_le_bytes());
            slot[66] = kind;
            slot[67] = 1;
            slot[68..72].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
            slot[72..76].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
            slot[76..80].copy_from_slice(&child.to_le_bytes());
            slot[116..120].copy_from_slice(&start.to_le_bytes());
            slot[120..124].copy_from_slice(&len.to_le_bytes());
        };
        write_entry(&mut dir[0..128], "Root Entry", 5, 1, 0xFFFF_FFFE, 0);
        write_entry(&mut dir[128..256], "Workbook", 2, 0xFFFF_FFFF, 2, wb.len() as u32);

        let mut ole = Vec::with_capacity(512 + 512 + 512 + wb.len());
        ole.extend_from_slice(&header);
        ole.extend_from_slice(&fat);
        ole.extend_from_slice(&dir);
        ole.extend_from_slice(&wb);
        ole
    }

    #[test]
    fn workbook_roundtrip_xlsx_and_biff8_xls() {
        let x = jobs::sheet_bytes(
            HEAD,
            &[json!({"登录名称":"=1+1","用户名称":"A & <B>","手机号码":"0135"})],
        );
        let table = read_sheet(&x).unwrap();
        assert_eq!(table[1][1], "=1+1");
        assert_eq!(table[1][2], "A & <B>");
        assert_eq!(table[1][4], "0135");
        assert!(read_sheet(b"not excel").is_err());

        let mut recs = Vec::new();
        for (c, h) in HEAD.iter().enumerate() {
            recs.push(biff_label(0, c as u16, h));
        }
        recs.push(biff_number(1, 0, 100.0));
        recs.push(biff_label(1, 1, "biffuser"));
        recs.push(biff_label(1, 2, "BIFF用户"));
        recs.push(biff_label(1, 3, "biff@example.test"));
        recs.push(biff_number(1, 4, 13800138000.0));
        recs.push(biff_label(1, 5, "男"));
        recs.push(biff_label(1, 6, "停用"));
        let xls = build_biff8_xls(2, 7, &recs);
        let parsed = read_sheet(&xls).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0][1], "登录名称");
        assert_eq!(parsed[1][0], "100");
        assert_eq!(parsed[1][1], "biffuser");
        assert_eq!(parsed[1][2], "BIFF用户");
        assert_eq!(parsed[1][4], "13800138000");
        assert_eq!(parsed[1][6], "停用");

        // Sparse-sheet memory bomb must be rejected with bounded memory.
        let bomb = build_biff8_xls(2, 7, &[biff_label(0, 0, "登录名称"), biff_number(50_000, 200, 1.0)]);
        assert!(read_sheet(&bomb).is_err());

        // Inverted DIMENSIONS (first_row > last_row) and RK/MULRK decoding.
        let mut bad_dim = [0u8; 14];
        bad_dim[0..4].copy_from_slice(&5u32.to_le_bytes());
        bad_dim[4..8].copy_from_slice(&2u32.to_le_bytes());
        let inv = build_biff8_xls(2, 7, &[biff_record(0x0200, &bad_dim), biff_label(0, 0, "登录名称")]);
        assert!(read_sheet(&inv).is_err());

        // Duplicate Workbook directory entry must be rejected.
        let mut dup = xls.clone();
        let wb_entry = dup[1024 + 128..1024 + 256].to_vec();
        dup[1024 + 256..1024 + 384].copy_from_slice(&wb_entry);
        assert!(read_sheet(&dup).is_err());

        // RK integer & MULRK decoding.
        assert_eq!(format_number(decode_rk((100u32 << 2) | 0x02)).unwrap(), "100");
        assert_eq!(format_number(decode_rk((12345u32 << 2) | 0x03)).unwrap(), "123.45");

        // SST + CONTINUE splitting mid-string + LABELSST + oversized SST rejection.
        let mut sst_part1 = Vec::new();
        sst_part1.extend_from_slice(&2u32.to_le_bytes()); // total
        sst_part1.extend_from_slice(&2u32.to_le_bytes()); // unique
        sst_part1.extend_from_slice(&4u16.to_le_bytes()); // "登录名称" (4 UTF-16 chars)
        sst_part1.push(1); // UTF-16LE
        let hdr_units: Vec<u16> = "登录名称".encode_utf16().collect();
        for &u in &hdr_units[..2] {
            sst_part1.extend_from_slice(&u.to_le_bytes());
        }
        let mut cont = vec![1u8]; // continued as UTF-16LE
        for &u in &hdr_units[2..] {
            cont.extend_from_slice(&u.to_le_bytes());
        }
        cont.extend_from_slice(&4u16.to_le_bytes()); // "sstu"
        cont.push(0); // compressed 8-bit
        cont.extend_from_slice(b"sstu");
        let mut cur = SstCursor {
            chunks: vec![&sst_part1[8..], &cont],
            ci: 0,
            off: 0,
        };
        let mut total = 0;
        assert_eq!(cur.read_sst_string(&mut total).unwrap(), "登录名称");
        assert_eq!(cur.read_sst_string(&mut total).unwrap(), "sstu");
        // Oversized unique_strings (> 4096) in SST must be rejected before allocation.
        let mut huge_sst = Vec::new();
        huge_sst.extend_from_slice(&99_999u32.to_le_bytes());
        huge_sst.extend_from_slice(&99_999u32.to_le_bytes());
        let mut bof_global = [0u8; 16];
        bof_global[0..2].copy_from_slice(&0x0600u16.to_le_bytes());
        bof_global[2..4].copy_from_slice(&0x0005u16.to_le_bytes());
        let mut g = biff_record(0x0809, &bof_global);
        g.extend_from_slice(&biff_record(0x00FC, &huge_sst));
        g.extend_from_slice(&biff_record(0x000A, &[]));
        // Wrap huge_sst workbook in OLE2 container and confirm immediate rejection.
        let mut bad_xls = xls.clone();
        bad_xls[1536..1536 + g.len()].copy_from_slice(&g);
        assert!(parse_biff8_xls(&bad_xls).is_err());

        // Hidden-only workbook (BOUNDSHEET visibility=0x01) must be rejected.
        let mut hidden_xls = xls.clone();
        // Locate BOUNDSHEET (0x0085) in Workbook stream (starts at byte 1536).
        let wb_slice = &mut hidden_xls[1536..];
        // Globals: BOF(4+16=20) + CODEPAGE(4+2=6) = offset 26 -> BOUNDSHEET header(4) + offset(4) + visibility(1)
        assert_eq!(&wb_slice[26..28], &0x0085u16.to_le_bytes());
        wb_slice[26 + 4 + 4] = 0x01; // hidden
        assert!(parse_biff8_xls(&hidden_xls).is_err());

        // Hidden first sheet followed by visible second sheet must skip hidden sheet and parse visible one.
        let mut bof_g = [0u8; 16];
        bof_g[0..2].copy_from_slice(&0x0600u16.to_le_bytes());
        bof_g[2..4].copy_from_slice(&0x0005u16.to_le_bytes());
        let mut bof_s = [0u8; 16];
        bof_s[0..2].copy_from_slice(&0x0600u16.to_le_bytes());
        bof_s[2..4].copy_from_slice(&0x0010u16.to_le_bytes());
        let mut g2 = biff_record(0x0809, &bof_g);
        let bs1_pos = g2.len();
        g2.extend_from_slice(&biff_record(0x0085, &[0, 0, 0, 0, 0x01, 0x00, 1, 0, b'H']));
        let bs2_pos = g2.len();
        g2.extend_from_slice(&biff_record(0x0085, &[0, 0, 0, 0, 0x00, 0x00, 1, 0, b'V']));
        g2.extend_from_slice(&biff_record(0x000A, &[]));
        let s1_off = g2.len() as u32;
        g2[bs1_pos + 4..bs1_pos + 8].copy_from_slice(&s1_off.to_le_bytes());
        g2.extend_from_slice(&biff_record(0x0809, &bof_s));
        // Put an out-of-bounds cell inside the hidden sheet to prove hidden sheet is ignored!
        g2.extend_from_slice(&biff_number(60_000, 200, 9.0));
        g2.extend_from_slice(&biff_record(0x000A, &[]));
        let s2_off = g2.len() as u32;
        g2[bs2_pos + 4..bs2_pos + 8].copy_from_slice(&s2_off.to_le_bytes());
        g2.extend_from_slice(&biff_record(0x0809, &bof_s));
        g2.extend_from_slice(&biff_label(0, 0, "登录名称"));
        g2.extend_from_slice(&biff_label(0, 1, "用户名称"));
        g2.extend_from_slice(&biff_label(1, 0, "visuser"));
        g2.extend_from_slice(&biff_label(1, 1, "可见表用户"));
        g2.extend_from_slice(&biff_record(0x000A, &[]));
        let mut two_sheet = xls.clone();
        two_sheet[1536..1536 + g2.len()].copy_from_slice(&g2);
        let vis = read_sheet(&two_sheet).unwrap();
        assert_eq!(vis[1][0], "visuser");
        assert_eq!(vis[1][1], "可见表用户");

        // Missing worksheet EOF (truncated substream) must be rejected.
        let mut no_eof = xls.clone();
        // Zero out all EOF records (0x000A, len 0) after globals so sheet never reaches EOF.
        let wb_mut = &mut no_eof[1536..];
        let mut cursor = 0usize;
        let mut seen_eof = 0usize;
        while cursor + 4 <= wb_mut.len() {
            let id = u16::from_le_bytes([wb_mut[cursor], wb_mut[cursor + 1]]);
            let ln = u16::from_le_bytes([wb_mut[cursor + 2], wb_mut[cursor + 3]]) as usize;
            if id == 0x000A && ln == 0 {
                seen_eof += 1;
                if seen_eof == 2 {
                    wb_mut[cursor..cursor + 2].copy_from_slice(&0x0000u16.to_le_bytes());
                    break;
                }
            }
            cursor += 4 + ln;
        }
        assert_eq!(seen_eof, 2);
        assert!(parse_biff8_xls(&no_eof).is_err());

        // Missing globals EOF must be rejected.
        let mut no_global_eof = xls.clone();
        let wb_mut2 = &mut no_global_eof[1536..];
        // Globals EOF is right after BOUNDSHEET (26 + 4 + 13 = 43).
        assert_eq!(&wb_mut2[43..45], &0x000Au16.to_le_bytes());
        wb_mut2[43..45].copy_from_slice(&0x0000u16.to_le_bytes());
        assert!(parse_biff8_xls(&no_global_eof).is_err());
    }

    #[test]
    fn update_support_and_config_allowlist() {
        for (query, expected) in [
            ("", false),
            ("updateSupport=0", false),
            ("updateSupport=false", false),
            ("updateSupport=1", true),
            ("updateSupport=true", true),
            ("updateSupport=TRUE", true),
        ] {
            let uri: axum::http::Uri = if query.is_empty() {
                "/x".parse().unwrap()
            } else {
                format!("/x?{query}").parse().unwrap()
            };
            let parsed: axum::extract::Query<Options> =
                axum::extract::Query::try_from_uri(&uri).unwrap();
            assert_eq!(parsed.0.update, expected, "query={query}");
        }
        let bad_uri: axum::http::Uri = "/x?updateSupport=yes".parse().unwrap();
        assert!(axum::extract::Query::<Options>::try_from_uri(&bad_uri).is_err());
        assert!(is_exportable_config("sys.account.captchaEnabled"));
        assert!(!is_exportable_config("sys.user.initPassword"));
        assert!(!is_exportable_config("mail.smtpPwd"));
        assert!(!is_exportable_config("dns.accessKey"));
    }
}
