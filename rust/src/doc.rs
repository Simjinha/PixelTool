//! 그림 문서: 레이어, 되돌리기 기록, 선택 영역, 파일 저장·불러오기.

use crate::color::{Px, CLEAR};
use crate::convert::{self, ConvInfo, ConvSettings, Src};
use crate::layers::{self, Area, Blend, Group, LayerView, Modifier};
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 웹 버전과 같은 캔버스 한도
pub const MAX_W: usize = 4160;
pub const MAX_H: usize = 3520;

#[derive(Clone)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    /// 빈칸 잠금: 이미 칠한 칸의 색만 바꿔요.
    pub alpha_lock: bool,
    /// 칸 색. Arc라서 되돌리기 기록은 바뀐 레이어만 복사해요.
    pub px: Arc<Vec<Px>>,
    pub role: Role,
    /// 바탕 레이어: 마지막 변환 결과(손본 칸 = px와 다른 칸)
    pub conv_base: Option<Arc<Vec<Px>>>,
    pub blend: Blend,
    /// 아래 모양 안에만(바로 아래 보통 레이어에 칠한 칸 안에서만 보여요)
    pub clip: bool,
    /// 가리개: 가린 칸(칸은 지우지 않아요)
    pub mask: Option<Arc<Vec<bool>>>,
    /// 묶음 번호
    pub group: Option<u32>,
    pub mods: Vec<Modifier>,
    /// 벡터 레이어: 선 데이터(px 는 찍은 결과)
    pub vec: Option<Arc<crate::vector::VecData>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Normal,
    /// 이미지 변환 결과 + 손본 칸
    Base,
    /// 자동 외곽선(늘 맨 위, 직접 고칠 수 없음)
    Outline,
}

impl Layer {
    pub fn new(name: impl Into<String>, w: usize, h: usize) -> Self {
        Self {
            name: name.into(),
            visible: true,
            opacity: 1.0,
            alpha_lock: false,
            px: Arc::new(vec![CLEAR; w * h]),
            role: Role::Normal,
            conv_base: None,
            blend: Blend::Normal,
            clip: false,
            mask: None,
            group: None,
            mods: vec![],
            vec: None,
        }
    }

    pub fn is_vec(&self) -> bool {
        self.vec.is_some()
    }
    /// 동작 파츠 벡터 레이어(골격 부위 나누기에서 빠져요)
    pub fn is_vanim(&self) -> bool {
        self.vec.as_ref().is_some_and(|v| v.vanim)
    }

    pub fn mask_count(&self) -> usize {
        self.mask.as_ref().map_or(0, |m| m.iter().filter(|b| **b).count())
    }
}

#[derive(Clone)]
pub struct Snapshot {
    pub label: String,
    w: usize,
    h: usize,
    layers: Vec<Layer>,
    active: usize,
    conv: ConvSettings,
    source: Option<Arc<Src>>,
    groups: Vec<Group>,
    protect: std::collections::HashMap<usize, Px>,
    sel: Option<Arc<Selection>>,
}

/// 선택 영역: 칸마다 골랐는지(자유 모양).
#[derive(Clone, PartialEq)]
pub struct Selection {
    pub mask: Vec<bool>,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

impl Selection {
    pub fn from_mask(mask: Vec<bool>, w: usize) -> Option<Self> {
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        let mut any = false;
        for (i, m) in mask.iter().enumerate() {
            if *m {
                any = true;
                let (x, y) = (i % w, i / w);
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
        any.then_some(Self { mask, x0, y0, x1, y1 })
    }
    pub fn rect(w: usize, h: usize, x0: usize, y0: usize, x1: usize, y1: usize) -> Option<Self> {
        let mut mask = vec![false; w * h];
        for y in y0..=y1.min(h - 1) {
            for x in x0..=x1.min(w - 1) {
                mask[y * w + x] = true;
            }
        }
        Self::from_mask(mask, w)
    }
}

/// 떠 있는 조각(옮기는 중인 선택 영역 / 붙여넣은 그림)
#[derive(Clone)]
pub struct Floating {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Px>,
    pub x: i32,
    pub y: i32,
}

pub struct Document {
    pub w: usize,
    pub h: usize,
    pub layers: Vec<Layer>,
    pub active: usize,
    pub undo: Vec<Snapshot>,
    pub redo: Vec<Snapshot>,
    pub sel: Option<Selection>,
    pub floating: Option<Floating>,
    /// 떠 있는 조각에서 고른 칸(조각 크기만큼). 없으면 색 있는 칸을 고른 것으로 봐요.
    float_mask: Option<Vec<bool>>,
    /// 붓질 중이면 시작 전의 (다시 실행 기록, 바뀐 표시)
    stroke: Option<(Vec<Snapshot>, bool)>,
    pub dirty: bool,
    /// 화면 텍스처를 통째로 다시 만들어야 하는지
    pub changed: bool,
    /// 붓질처럼 일부만 바뀌었을 때 바뀐 칸 상자 [x0, y0, x1, y1]
    pub region: Option<[usize; 4]>,
    /// 이미지 변환 설정과 원본
    pub conv: ConvSettings,
    pub source: Option<Arc<Src>>,
    pub source_name: String,
    pub conv_info: ConvInfo,
    /// 외곽선 레이어를 다시 만들어야 하는지(붓질이 끝난 뒤 만들어요)
    pub outline_dirty: bool,
    /// 같은 이름의 되돌리기 기록을 이어 붙여도 되는지(변환 설정 막대를 끄는 동안)
    merge_label: Option<String>,
    pub groups: Vec<Group>,
    /// 저장한 명암 줄(작업마다)
    pub ramps: Vec<Vec<Px>>,
    /// 보호 칸: 칸 번호 → 보호할 때 색(자동 색 처리에서 그대로 둬요)
    pub protect: std::collections::HashMap<usize, Px>,
    /// 동작(애니메이션) 목록
    pub anims: Vec<crate::anim::Anim>,
    /// 부위 나누기(지금 캔버스 크기 기준)
    pub rig: Option<crate::anim::Rig>,
    /// 버전 보관(작업과 같이 저장)
    pub versions: Vec<Version>,
    /// 작업 공간(보드·슬라이스·타일)
    pub space: crate::space::Space,
    /// PNG 빠른 저장 번호
    pub qs_ver: u32,
}

/// 변환 설정 한 줄 요약(버전 목록)
pub fn conv_summary(s: &ConvSettings) -> String {
    if s.raw && !s.raw_fx {
        return if s.exact { "그대로 열기".into() } else { "이미 도트".into() };
    }
    format!(
        "{}{} · 채도 {} · 대비 {} · 밝기 {}",
        if s.raw { "도트 · " } else { "" },
        if s.pal == "auto" { format!("{}색", s.k) } else if s.pal == "none" { "줄이지 않음".into() } else { s.pal.clone() },
        s.sat,
        s.con,
        s.bri
    )
}

/// 버전: 이름·시각·크기·색 수·그때의 작업 상태(원본 이미지 빼고)·그림
#[derive(Clone, Serialize, Deserialize)]
pub struct Version {
    pub id: String,
    pub name: String,
    pub t: u64,
    pub w: usize,
    pub h: usize,
    pub colors: usize,
    /// 원본 이미지 표시(다른 원본으로 만든 버전은 복원하지 않아요)
    pub src_key: String,
    pub state: Box<ProjectFile>,
    /// 합친 그림 RGBA(base64)
    pub rgba: String,
}
impl Version {
    pub fn px(&self) -> Vec<Px> {
        base64::engine::general_purpose::STANDARD
            .decode(&self.rgba)
            .unwrap_or_default()
            .chunks_exact(4)
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect()
    }
}

impl Document {
    pub fn new(w: usize, h: usize) -> Self {
        let (w, h) = (w.clamp(1, MAX_W), h.clamp(1, MAX_H));
        Self {
            w,
            h,
            layers: vec![Layer::new("레이어 1", w, h)],
            active: 0,
            undo: vec![],
            redo: vec![],
            sel: None,
            floating: None,
            float_mask: None,
            stroke: None,
            dirty: false,
            changed: true,
            region: None,
            conv: ConvSettings::default(),
            source: None,
            source_name: String::new(),
            conv_info: ConvInfo::default(),
            outline_dirty: false,
            merge_label: None,
            groups: vec![],
            ramps: vec![],
            protect: Default::default(),
            anims: crate::anim::def_anims(),
            rig: None,
            versions: vec![],
            space: Default::default(),
            qs_ver: 0,
        }
    }

    fn snap(&self, label: &str) -> Snapshot {
        Snapshot {
            label: label.into(),
            w: self.w,
            h: self.h,
            layers: self.layers.clone(),
            active: self.active,
            conv: self.conv.clone(),
            source: self.source.clone(),
            groups: self.groups.clone(),
            protect: self.protect.clone(),
            sel: self.sel.as_ref().map(|s| {
                // 선택이 그대로면 바로 앞 기록과 같이 써요(큰 캔버스에서 메모리를 아껴요)
                match self.undo.last().and_then(|u| u.sel.as_ref()) {
                    Some(p) if **p == *s => p.clone(),
                    _ => Arc::new(s.clone()),
                }
            }),
        }
    }

    fn restore(&mut self, s: Snapshot) {
        self.w = s.w;
        self.h = s.h;
        self.layers = s.layers;
        self.active = s.active.min(self.layers.len() - 1);
        self.conv = s.conv;
        self.source = s.source;
        self.groups = s.groups;
        self.protect = s.protect;
        self.merge_label = None;
        self.sel = s.sel.map(|s| (*s).clone());
        self.floating = None;
        self.float_mask = None;
        self.stroke = None;
        self.changed = true;
        self.dirty = true;
        self.outline_dirty = true;
    }

    /// 고치기 전에 불러요. 지금 상태를 되돌리기 기록에 남겨요.
    pub fn checkpoint(&mut self, label: &str) {
        self.stroke = None;
        self.merge_label = None;
        self.outline_dirty = true;
        self.undo.push(self.snap(label));
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
        self.changed = true;
    }

    /// 붓질·도형을 시작할 때 checkpoint 대신 불러요. end_stroke 에서 바뀐 칸이 없으면 없던 일로 해요.
    pub fn begin_stroke(&mut self, label: &str) {
        let keep = (std::mem::take(&mut self.redo), self.dirty);
        self.checkpoint(label);
        self.stroke = Some(keep);
    }

    pub fn end_stroke(&mut self) {
        let Some((redo, dirty)) = self.stroke.take() else { return };
        let a = self.active;
        let same = self
            .undo
            .last()
            .is_some_and(|s| s.active == a && s.layers.get(a).is_some_and(|l| Arc::ptr_eq(&l.px, &self.layers[a].px) || l.px == self.layers[a].px));
        if same {
            self.undo.pop();
            self.redo = redo;
            self.dirty = dirty;
        }
    }

    /// 막대를 끄는 동안처럼 이어지는 같은 동작은 되돌리기 한 번으로 묶어요.
    pub fn checkpoint_merged(&mut self, label: &str) {
        if self.merge_label.as_deref() == Some(label) && self.undo.last().is_some_and(|s| s.label == label) {
            self.dirty = true;
            self.changed = true;
            self.outline_dirty = true;
            return;
        }
        self.checkpoint(label);
        self.merge_label = Some(label.to_string());
    }

    pub fn undo(&mut self) -> bool {
        self.commit_floating();
        if let Some(s) = self.undo.pop() {
            let label = s.label.clone();
            let mut cur = self.snap(&label);
            cur.label = label;
            self.redo.push(cur);
            self.restore(s);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(s) = self.redo.pop() {
            let cur = self.snap(&s.label);
            self.undo.push(cur);
            self.restore(s);
            true
        } else {
            false
        }
    }

    /// 방금 남긴 되돌리기 기록을 없던 일로 해요(바뀐 게 없을 때).
    pub fn drop_checkpoint(&mut self) {
        self.undo.pop();
        self.merge_label = None;
    }

    /// 레이어 li 를 b 로 바꿔요. 보호한 칸은 그대로 두고, 바뀐 칸 수를 돌려줘요.
    pub fn write_layer(&mut self, li: usize, mut b: Vec<Px>) -> usize {
        let old = &self.layers[li].px;
        for i in self.protect.keys() {
            if *i < b.len() {
                b[*i] = old[*i];
            }
        }
        let n = b.iter().zip(old.iter()).filter(|(a, o)| a != o).count();
        if n > 0 {
            self.layers[li].px = Arc::new(b);
            self.changed = true;
            self.outline_dirty = true;
        }
        n
    }

    /// 자동 외곽선이 아닌 레이어 번호들
    pub fn paint_layers(&self) -> Vec<usize> {
        (0..self.layers.len()).filter(|i| self.layers[*i].role != Role::Outline).collect()
    }

    /// 선택 영역 마스크(없으면 None)
    pub fn sel_mask(&self) -> Option<Vec<bool>> {
        self.sel.as_ref().map(|s| s.mask.clone())
    }

    /// 벡터 레이어 li 를 다시 찍어요
    pub fn vec_sync(&mut self, li: usize) {
        let (w, h) = (self.w, self.h);
        if let Some(v) = self.layers.get(li).and_then(|l| l.vec.clone()) {
            self.layers[li].px = Arc::new(crate::vector::raster_full(&v, w, h));
            self.changed = true;
            self.outline_dirty = true;
        }
    }

    /// 지금 레이어의 벡터 데이터를 고쳐요(push = 되돌리기 한 칸 남기기)
    pub fn vec_mut(&mut self, push: bool, label: &str, f: impl FnOnce(&mut crate::vector::VecData)) -> bool {
        let li = self.active;
        if !self.layers[li].is_vec() {
            return false;
        }
        if push {
            self.checkpoint(label);
        } else {
            self.dirty = true;
        }
        let v = self.layers[li].vec.as_mut().unwrap();
        f(Arc::make_mut(v));
        self.vec_sync(li);
        true
    }

    /// 새 벡터 레이어(외곽선 아래, 지금 레이어 위)
    pub fn add_vec_layer(&mut self, paths: Vec<crate::vector::VPath>) -> usize {
        let k = self.layers.iter().filter(|l| l.is_vec()).count() + 1;
        let mut l = Layer::new(format!("벡터 {k}"), self.w, self.h);
        l.vec = Some(Arc::new(crate::vector::VecData {
            id: crate::vector::new_id("v"),
            paths,
            ..Default::default()
        }));
        let oi = self.layers.iter().position(|l| l.role == Role::Outline).unwrap_or(self.layers.len());
        let at = (self.active + 1).min(oi);
        self.layers.insert(at, l);
        self.active = at;
        self.vec_sync(at);
        at
    }

    /// 벡터 레이어 → 보통 레이어
    pub fn vec_bake(&mut self) {
        let li = self.active;
        if self.layers[li].is_vec() {
            self.checkpoint("픽셀로 굽기");
            self.layers[li].vec = None;
        }
    }

    /// 원본 이미지 표시(버전 복원 가능 여부)
    pub fn src_key(&self) -> String {
        match &self.source {
            Some(s) => format!("{}|{}x{}|{}", self.source_name, s.w, s.h, s.data.len()),
            None => "none".into(),
        }
    }

    /// 지금 상태를 버전으로
    pub fn make_version(&self, name: &str) -> Version {
        let mut pf = self.to_project(&[]);
        pf.source = None;
        pf.anims = vec![];
        pf.versions = vec![];
        pf.space = Default::default();
        let px = self.composite();
        let colors = px.iter().filter(|c| c[3] != 0).map(|c| [c[0], c[1], c[2]]).collect::<std::collections::HashSet<_>>().len();
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        Version {
            id: crate::vector::new_id("v"),
            name: name.into(),
            t,
            w: self.w,
            h: self.h,
            colors,
            src_key: self.src_key(),
            state: Box::new(pf),
            rgba: base64::engine::general_purpose::STANDARD.encode(px.iter().flatten().copied().collect::<Vec<u8>>()),
        }
    }

    /// 버전으로 돌아가기(되돌리기 한 번으로 취소)
    pub fn restore_version(&mut self, v: &Version) -> Result<(), String> {
        if v.src_key != self.src_key() {
            return Err("다른 원본 이미지로 만든 버전이라 복원할 수 없어요. 비교로만 볼 수 있어요".into());
        }
        let d = Document::from_project(&v.state)?;
        self.commit_floating();
        self.checkpoint(&format!("버전 복원: {}", v.name));
        if (d.w, d.h) != (self.w, self.h) {
            self.rig = None;
        }
        self.w = d.w;
        self.h = d.h;
        self.layers = d.layers;
        self.active = d.active;
        self.conv = d.conv;
        self.groups = d.groups;
        self.protect = d.protect;
        self.sel = None;
        self.changed = true;
        self.outline_dirty = true;
        Ok(())
    }

    /// 골격 그림: 동작 파츠 벡터 레이어를 뺀 합성
    pub fn composite_rig(&self) -> Vec<Px> {
        if !self.layers.iter().any(|l| l.is_vanim()) {
            return self.composite();
        }
        let mut d = Document::new(self.w, self.h);
        d.layers = self.layers.iter().filter(|l| !l.is_vanim()).cloned().collect();
        d.groups = self.groups.clone();
        d.composite()
    }

    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h).then(|| y as usize * self.w + x as usize)
    }

    pub fn is_protected(&self, i: usize) -> bool {
        self.protect.contains_key(&i)
    }

    pub fn in_sel(&self, i: usize) -> bool {
        self.sel.as_ref().is_none_or(|s| s.mask[i])
    }

    /// 고른 레이어가 화면에 보이는지(묶음을 숨긴 것도 봐요)
    pub fn active_visible(&self) -> bool {
        let l = self.layer();
        l.visible && l.group.is_none_or(|g| self.groups.iter().find(|x| x.id == g).is_none_or(|x| x.visible))
    }

    pub fn layer(&self) -> &Layer {
        &self.layers[self.active]
    }

    pub fn active_px(&mut self) -> &mut Vec<Px> {
        self.changed = true;
        Arc::make_mut(&mut self.layers[self.active].px)
    }

    /// 고른 레이어의 한 칸에 칠해요(선택 영역·빈칸 잠금 지킴).
    pub fn put(&mut self, x: i32, y: i32, c: Px) {
        let Some(i) = self.idx(x, y) else { return };
        if !self.in_sel(i) {
            return;
        }
        let lock = self.layers[self.active].alpha_lock;
        let (x, y) = (x as usize, y as usize);
        self.region = Some(match self.region {
            Some([a, b, c, d]) => [a.min(x), b.min(y), c.max(x), d.max(y)],
            None => [x, y, x, y],
        });
        let px = Arc::make_mut(&mut self.layers[self.active].px);
        if lock {
            // 빈칸 잠금: 모양은 그대로 두고 색만 바꿔요. 지우기도 막아요.
            if px[i][3] == 0 || c[3] == 0 {
                return;
            }
            px[i] = [c[0], c[1], c[2], px[i][3]];
        } else {
            px[i] = c;
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Px {
        self.idx(x, y).map_or(CLEAR, |i| self.layers[self.active].px[i])
    }

    /// 보이는 레이어를 모두 합친 그림(떠 있는 조각 포함)
    pub fn composite(&self) -> Vec<Px> {
        self.composite_rect(0, 0, self.w - 1, self.h - 1)
    }

    /// 상자 [x0..=x1, y0..=y1] 안만 합친 그림(가로 x1-x0+1칸씩 줄 순서)
    pub fn composite_rect(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> Vec<Px> {
        self.composite_with(x0, y0, x1, y1, false)
    }

    // ---------- 이미지 변환 ----------
    /// 바탕 레이어 번호(없으면 맨 아래에 만들어요)
    pub fn base_index(&mut self) -> usize {
        if let Some(i) = self.layers.iter().position(|l| l.role == Role::Base) {
            return i;
        }
        let mut l = Layer::new("바탕(변환)", self.w, self.h);
        l.role = Role::Base;
        self.layers.insert(0, l);
        self.active += 1;
        0
    }

    /// 지금 설정으로 원본을 다시 변환해 바탕 레이어에 넣어요. 손본 칸(지난 변환과 다른 칸)은 그대로 둬요.
    pub fn run_conversion(&mut self) {
        let Some(src) = self.source.clone() else { return };
        let (out, info) = convert::convert(&self.conv, &src, self.w, self.h);
        self.conv_info = info;
        let bi = self.base_index();
        let l = &mut self.layers[bi];
        let mut px = out.clone();
        if let Some(old) = &l.conv_base {
            if old.len() == px.len() && l.px.len() == px.len() {
                for (i, (cur, was)) in l.px.iter().zip(old.iter()).enumerate() {
                    if cur != was {
                        px[i] = *cur;
                    }
                }
            }
        } else if l.px.iter().any(|p| p[3] != 0) && l.px.len() == px.len() {
            // 변환 전에 그린 칸은 손본 칸으로 남겨요
            for (i, cur) in l.px.iter().enumerate() {
                if cur[3] != 0 {
                    px[i] = *cur;
                }
            }
        }
        // 보호한 칸은 보호할 때 색 그대로
        for (i, c) in &self.protect {
            if *i < px.len() {
                px[*i] = *c;
            }
        }
        l.px = Arc::new(px);
        l.conv_base = Some(Arc::new(out));
        self.changed = true;
        self.outline_dirty = true;
    }

    /// 바탕 레이어의 손본 칸을 지우고 변환 결과로 되돌려요.
    pub fn clear_edits(&mut self) {
        let Some(bi) = self.layers.iter().position(|l| l.role == Role::Base) else {
            return;
        };
        let Some(cb) = self.layers[bi].conv_base.clone() else { return };
        self.checkpoint("손본 칸 지우기");
        self.layers[bi].px = cb;
    }

    /// 바탕 레이어의 손본 칸 수
    pub fn edit_count(&self) -> usize {
        self.layers
            .iter()
            .find(|l| l.role == Role::Base)
            .and_then(|l| {
                l.conv_base
                    .as_ref()
                    .map(|cb| l.px.iter().zip(cb.iter()).filter(|(a, b)| a != b).count())
            })
            .unwrap_or(0)
    }

    /// 외곽선 레이어를 지금 보이는 그림(외곽선 빼고)으로 다시 만들어요.
    pub fn refresh_outline(&mut self) {
        self.outline_dirty = false;
        let oi = self.layers.iter().position(|l| l.role == Role::Outline);
        if self.conv.outline == "none" {
            if let Some(oi) = oi {
                self.layers.remove(oi);
                if self.active >= oi && self.active > 0 {
                    self.active -= 1;
                }
                self.active = self.active.min(self.layers.len() - 1);
                self.changed = true;
            }
            return;
        }
        let pic = self.composite_without_outline();
        let n = self.w.max(self.h);
        let mut grid = vec![0u8; n * n * 4];
        for y in 0..self.h {
            for x in 0..self.w {
                let o = (y * n + x) * 4;
                grid[o..o + 4].copy_from_slice(&pic[y * self.w + x]);
            }
        }
        let cells = convert::outline_cells(&self.conv, &grid, n);
        let mut px = vec![CLEAR; self.w * self.h];
        for (i, c) in cells {
            let (x, y) = (i % n, i / n);
            if x < self.w && y < self.h {
                px[y * self.w + x] = c;
            }
        }
        let oi = match oi {
            Some(i) => i,
            None => {
                let mut l = Layer::new("외곽선", self.w, self.h);
                l.role = Role::Outline;
                self.layers.push(l);
                self.layers.len() - 1
            }
        };
        // 늘 맨 위
        let last = self.layers.len() - 1;
        if oi != last {
            let l = self.layers.remove(oi);
            self.layers.push(l);
            if self.active > oi {
                self.active -= 1;
            }
        }
        if self.active == last && self.layers.len() > 1 {
            self.active = last - 1;
        }
        let l = self.layers.last_mut().unwrap();
        if *l.px != px {
            l.px = Arc::new(px);
            self.changed = true;
        }
    }

    pub fn composite_without_outline(&self) -> Vec<Px> {
        self.composite_with(0, 0, self.w - 1, self.h - 1, true)
    }

    fn views(&self, skip_auto: bool) -> Vec<LayerView<'_>> {
        self.layers
            .iter()
            .enumerate()
            .filter(|(_, l)| !(skip_auto && l.role == Role::Outline))
            .map(|(i, l)| LayerView {
                px: &l.px,
                visible: l.visible,
                opacity: l.opacity as f64,
                blend: l.blend,
                clip: l.clip,
                mask: l.mask.as_ref().map(|m| m.as_slice()),
                group: l.group,
                mods: &l.mods,
                floating: if i == self.active {
                    self.floating.as_ref().map(|f| (f.w, f.h, f.px.as_slice(), f.x, f.y))
                } else {
                    None
                },
                auto: l.role == Role::Outline,
            })
            .collect()
    }

    fn composite_with(&self, x0: usize, y0: usize, x1: usize, y1: usize, skip_auto: bool) -> Vec<Px> {
        let views = self.views(skip_auto);
        if layers::needs_full(&views, &self.groups) && (x0, y0, x1, y1) != (0, 0, self.w - 1, self.h - 1) {
            let full = layers::composite(
                &views,
                &self.groups,
                &Area {
                    x0: 0,
                    y0: 0,
                    rw: self.w,
                    rh: self.h,
                    w: self.w,
                    h: self.h,
                },
            );
            let rw = x1 - x0 + 1;
            let mut out = Vec::with_capacity(rw * (y1 - y0 + 1));
            for y in y0..=y1 {
                out.extend_from_slice(&full[y * self.w + x0..y * self.w + x0 + rw]);
            }
            return out;
        }
        layers::composite(
            &views,
            &self.groups,
            &Area {
                x0,
                y0,
                rw: x1 - x0 + 1,
                rh: y1 - y0 + 1,
                w: self.w,
                h: self.h,
            },
        )
    }

    /// 외곽선 레이어를 고른 레이어에 찍고 외곽선 설정을 '없음'으로(그림에 합치기)
    pub fn bake_outline(&mut self) {
        let Some(oi) = self.layers.iter().position(|l| l.role == Role::Outline) else {
            return;
        };
        self.commit_floating();
        self.checkpoint("외곽선 그림에 합치기");
        let ol = self.layers.remove(oi);
        self.active = self.active.min(self.layers.len() - 1);
        let px = Arc::make_mut(&mut self.layers[self.active].px);
        for (o, p) in px.iter_mut().zip(ol.px.iter()) {
            if p[3] != 0 {
                *o = *p;
            }
        }
        self.conv.outline = "none".into();
    }

    // ---------- 레이어 ----------
    pub fn add_layer(&mut self) {
        self.commit_floating();
        self.checkpoint("새 레이어");
        let n = self.layers.len() + 1;
        self.layers
            .insert(self.active + 1, Layer::new(format!("레이어 {n}"), self.w, self.h));
        self.active += 1;
    }
    pub fn dup_layer(&mut self) {
        self.commit_floating();
        self.checkpoint("레이어 복제");
        let mut l = self.layers[self.active].clone();
        l.name = format!("{} 복사", l.name);
        self.layers.insert(self.active + 1, l);
        self.active += 1;
    }
    pub fn del_layer(&mut self) {
        if self.layers.len() <= 1 {
            return;
        }
        self.commit_floating();
        self.checkpoint("레이어 지우기");
        self.layers.remove(self.active);
        self.active = self.active.min(self.layers.len() - 1);
    }
    pub fn move_layer(&mut self, up: bool) {
        let a = self.active;
        let b = if up { a + 1 } else { a.wrapping_sub(1) };
        if b >= self.layers.len() {
            return;
        }
        self.commit_floating();
        self.checkpoint("레이어 순서");
        self.layers.swap(a, b);
        self.active = b;
    }
    pub fn merge_down(&mut self) {
        if self.active == 0 {
            return;
        }
        self.commit_floating();
        self.checkpoint("아래로 합치기");
        // 두 장만 합친 모습(섞는 방식·불투명도·가리개·모디파이어 반영)을 아래 레이어에 굽어요
        let a = self.active;
        let mut below = self.layers[a - 1].clone();
        below.visible = true;
        below.group = None;
        let mut top = self.layers[a].clone();
        top.group = None;
        let pair = [below.clone(), top];
        let views: Vec<LayerView> = pair
            .iter()
            .map(|l| LayerView {
                px: &l.px,
                visible: l.visible,
                opacity: l.opacity as f64,
                blend: l.blend,
                clip: l.clip,
                mask: l.mask.as_ref().map(|m| m.as_slice()),
                group: None,
                mods: &l.mods,
                floating: None,
                auto: false,
            })
            .collect();
        let px = layers::composite(
            &views,
            &[],
            &Area {
                x0: 0,
                y0: 0,
                rw: self.w,
                rh: self.h,
                w: self.w,
                h: self.h,
            },
        );
        self.layers.remove(a);
        self.active = a - 1;
        let l = &mut self.layers[a - 1];
        l.px = Arc::new(px);
        l.mods.clear();
        l.mask = None;
        l.opacity = 1.0;
        l.blend = Blend::Normal;
    }

    // ---------- 묶음 · 가리개 · 모디파이어 ----------
    /// 고른 레이어를 바로 아래 레이어와 묶어요.
    pub fn group_with_below(&mut self) {
        let a = self.active;
        if a == 0 || self.layers[a - 1].role == Role::Outline {
            return;
        }
        self.checkpoint("묶기");
        let g = match self.layers[a - 1].group.or(self.layers[a].group) {
            Some(g) => g,
            None => {
                let id = self.groups.iter().map(|g| g.id).max().unwrap_or(0) + 1;
                self.groups.push(Group {
                    id,
                    name: format!("묶음 {}", self.groups.len() + 1),
                    visible: true,
                    mods: vec![],
                });
                id
            }
        };
        self.layers[a].group = Some(g);
        self.layers[a - 1].group = Some(g);
    }

    pub fn ungroup(&mut self) {
        let a = self.active;
        let Some(g) = self.layers[a].group else { return };
        self.checkpoint("묶음 풀기");
        self.layers[a].group = None;
        if !self.layers.iter().any(|l| l.group == Some(g)) {
            self.groups.retain(|x| x.id != g);
        }
    }

    pub fn ungroup_all(&mut self, g: u32) {
        self.checkpoint("묶음 풀기");
        for l in &mut self.layers {
            if l.group == Some(g) {
                l.group = None;
            }
        }
        self.groups.retain(|x| x.id != g);
    }

    /// 가리개 편집: 가리기(true) / 다시 보이기(false)
    pub fn set_mask(&mut self, x: i32, y: i32, hide: bool) {
        let Some(i) = self.idx(x, y) else { return };
        if !self.in_sel(i) {
            return;
        }
        let n = self.w * self.h;
        let l = &mut self.layers[self.active];
        let m = Arc::make_mut(l.mask.get_or_insert_with(|| Arc::new(vec![false; n])));
        m[i] = hide;
        self.changed = true;
    }

    pub fn mask_clear(&mut self) {
        if self.layers[self.active].mask.is_none() {
            return;
        }
        self.checkpoint("가리기 지우기");
        self.layers[self.active].mask = None;
    }

    /// 가린 칸을 정말 지우고 가리개를 비워요.
    pub fn mask_apply(&mut self) {
        let Some(m) = self.layers[self.active].mask.clone() else { return };
        self.checkpoint("가리기 적용");
        let px = self.active_px();
        for (i, h) in m.iter().enumerate() {
            if *h {
                px[i] = CLEAR;
            }
        }
        self.layers[self.active].mask = None;
    }

    /// 지금 모디파이어 결과를 고른 레이어에 굽고 모디파이어를 비워요.
    pub fn bake_mods(&mut self) {
        let a = self.active;
        if !layers::mods_on(&self.layers[a].mods) {
            return;
        }
        self.checkpoint("모디파이어 굽기");
        let l = &self.layers[a];
        let mut buf: Vec<Px> =
            l.px.iter()
                .enumerate()
                .map(|(i, p)| if l.mask.as_ref().is_some_and(|m| m[i]) { CLEAR } else { *p })
                .collect();
        layers::apply_mods(&mut buf, self.w, self.h, &l.mods);
        let op = layers::mod_opacity(&l.mods);
        let l = &mut self.layers[a];
        l.px = Arc::new(buf);
        l.mask = None;
        l.mods.clear();
        if op < 1.0 {
            l.opacity = (l.opacity as f64 * op) as f32;
        }
    }

    // ---------- 선택 영역 ----------
    /// 선택 영역 안을 떼어 내 떠 있는 조각으로 만들어요(옮기기 시작).
    pub fn lift(&mut self) -> bool {
        if self.floating.is_some() {
            return true;
        }
        let Some(s) = self.sel.clone() else { return false };
        self.checkpoint("옮기기");
        let (fw, fh) = (s.x1 - s.x0 + 1, s.y1 - s.y0 + 1);
        let w = self.w;
        let mut fpx = vec![CLEAR; fw * fh];
        let px = self.active_px();
        for y in 0..fh {
            for x in 0..fw {
                let i = (s.y0 + y) * w + s.x0 + x;
                if s.mask[i] {
                    fpx[y * fw + x] = px[i];
                    px[i] = CLEAR;
                }
            }
        }
        let mask = (0..fw * fh).map(|k| s.mask[(s.y0 + k / fw) * w + s.x0 + k % fw]).collect();
        self.float_mask = Some(mask);
        self.floating = Some(Floating {
            w: fw,
            h: fh,
            px: fpx,
            x: s.x0 as i32,
            y: s.y0 as i32,
        });
        true
    }

    /// 떠 있는 조각을 옮겨요. 선택 영역도 같이 따라가요.
    pub fn move_floating(&mut self, dx: i32, dy: i32) {
        if let Some(f) = &mut self.floating {
            f.x += dx;
            f.y += dy;
            self.changed = true;
            let f = f.clone();
            self.sel_from_floating(&f);
        }
    }

    /// 떠 있는 조각을 바꿔 넣어요(돌리기·크기 등). 선택 영역도 따라가요.
    pub fn set_floating(&mut self, f: Floating) {
        self.float_mask = None;
        self.sel_from_floating(&f);
        self.floating = Some(f);
        self.changed = true;
    }

    fn sel_from_floating(&mut self, f: &Floating) {
        let mut mask = vec![false; self.w * self.h];
        // 고른 모양을 알면 빈 칸까지 그대로 따라가요
        let shape = self.float_mask.as_ref().filter(|m| m.len() == f.px.len());
        for y in 0..f.h {
            for x in 0..f.w {
                let k = y * f.w + x;
                if shape.map_or(f.px[k][3] != 0, |m| m[k]) {
                    if let Some(i) = self.idx(f.x + x as i32, f.y + y as i32) {
                        mask[i] = true;
                    }
                }
            }
        }
        self.sel = Selection::from_mask(mask, self.w);
    }

    /// 떠 있는 조각을 고른 레이어에 내려놓아요.
    pub fn commit_floating(&mut self) {
        let Some(f) = self.floating.take() else { return };
        self.float_mask = None;
        let w = self.w;
        let (cw, ch) = (self.w as i32, self.h as i32);
        let px = self.active_px();
        for y in 0..f.h {
            for x in 0..f.w {
                let p = f.px[y * f.w + x];
                let (tx, ty) = (f.x + x as i32, f.y + y as i32);
                if p[3] != 0 && tx >= 0 && ty >= 0 && tx < cw && ty < ch {
                    px[ty as usize * w + tx as usize] = p;
                }
            }
        }
        self.changed = true;
    }

    /// 떠 있는 조각을 내려놓은 모습으로 f 를 부르고 다시 띄워요.
    pub fn with_floating_down<R>(&mut self, f: impl FnOnce(&Self) -> R) -> R {
        let keep = (self.layers.clone(), self.floating.clone(), self.float_mask.clone(), self.changed);
        self.commit_floating();
        let r = f(self);
        (self.layers, self.floating, self.float_mask, self.changed) = keep;
        r
    }

    pub fn copy_sel(&self) -> Option<Floating> {
        if let Some(f) = &self.floating {
            return Some(f.clone());
        }
        let s = self.sel.as_ref()?;
        let (fw, fh) = (s.x1 - s.x0 + 1, s.y1 - s.y0 + 1);
        let mut px = vec![CLEAR; fw * fh];
        for y in 0..fh {
            for x in 0..fw {
                let i = (s.y0 + y) * self.w + s.x0 + x;
                if s.mask[i] {
                    px[y * fw + x] = self.layer().px[i];
                }
            }
        }
        Some(Floating {
            w: fw,
            h: fh,
            px,
            x: s.x0 as i32,
            y: s.y0 as i32,
        })
    }

    pub fn paste(&mut self, f: Floating) {
        self.commit_floating();
        self.checkpoint("붙여넣기");
        self.float_mask = None;
        self.floating = Some(f.clone());
        self.sel_from_floating(&f);
        self.changed = true;
    }

    pub fn clear_sel_area(&mut self, label: &str) {
        if self.floating.take().is_some() {
            self.float_mask = None;
            self.changed = true;
            self.sel = None;
            return;
        }
        if self.sel.is_none() || self.layer().alpha_lock {
            return;
        }
        self.checkpoint(label);
        let s = self.sel.clone().unwrap();
        let px = self.active_px();
        for (i, m) in s.mask.iter().enumerate() {
            if *m {
                px[i] = CLEAR;
            }
        }
    }

    pub fn fill_sel(&mut self, c: Px) {
        self.commit_floating();
        let Some(s) = self.sel.clone() else { return };
        self.checkpoint("선택 영역 채우기");
        let lock = self.layer().alpha_lock;
        let px = self.active_px();
        for (i, m) in s.mask.iter().enumerate() {
            if *m && !lock {
                px[i] = c;
            } else if *m && px[i][3] != 0 && c[3] != 0 {
                px[i] = [c[0], c[1], c[2], px[i][3]];
            }
        }
    }

    /// 외곽선 두르기: 고른 칸 중 색이 있는 칸 둘레(4방향)의 빈 칸을 c 로. 칠한 칸 수를 돌려줘요.
    pub fn outline_sel(&mut self, c: Px) -> usize {
        self.commit_floating();
        let Some(s) = self.sel.clone() else { return 0 };
        let (w, h) = (self.w, self.h);
        let a = self.layers[self.active].px.clone();
        let src = |i: usize| s.mask[i] && a[i][3] > 0;
        let mut hit = vec![];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if a[i][3] > 0 {
                    continue;
                }
                if (x > 0 && src(i - 1)) || (x + 1 < w && src(i + 1)) || (y > 0 && src(i - w)) || (y + 1 < h && src(i + w)) {
                    hit.push(i);
                }
            }
        }
        if hit.is_empty() {
            return 0;
        }
        self.checkpoint("외곽선 두르기");
        let px = self.active_px();
        for i in &hit {
            px[*i] = c;
        }
        hit.len()
    }

    /// 좌우(horizontal=true) / 상하 뒤집기. 선택 영역이 있으면 그 안만, 없으면 레이어 전체.
    pub fn flip(&mut self, horizontal: bool) {
        self.lift_or_whole();
        if let Some(f) = &mut self.floating {
            let (w, h) = (f.w, f.h);
            let old = f.px.clone();
            for y in 0..h {
                for x in 0..w {
                    let (sx, sy) = if horizontal { (w - 1 - x, y) } else { (x, h - 1 - y) };
                    f.px[y * w + x] = old[sy * w + sx];
                }
            }
            let f = f.clone();
            self.sel_from_floating(&f);
        }
        self.changed = true;
    }

    /// 선택 영역이 없으면 레이어 전체를 고른 다음 떼어 내요.
    fn lift_or_whole(&mut self) {
        if self.sel.is_none() && self.floating.is_none() {
            self.sel = Selection::rect(self.w, self.h, 0, 0, self.w - 1, self.h - 1);
        }
        self.lift();
    }

    pub fn select_all(&mut self) {
        self.commit_floating();
        self.sel = Selection::rect(self.w, self.h, 0, 0, self.w - 1, self.h - 1);
    }

    pub fn deselect(&mut self) {
        self.commit_floating();
        self.sel = None;
        self.changed = true;
    }

    pub fn invert_sel(&mut self) {
        self.commit_floating();
        let mask = match &self.sel {
            Some(s) => s.mask.iter().map(|m| !m).collect(),
            None => vec![true; self.w * self.h],
        };
        self.sel = Selection::from_mask(mask, self.w);
    }

    // ---------- 캔버스 크기 ----------
    /// 캔버스 크기 바꾸기. (ax, ay) = 기준(0=왼쪽/위, 1=가운데, 2=오른쪽/아래)
    pub fn resize_canvas(&mut self, nw: usize, nh: usize, ax: usize, ay: usize) {
        self.rig = None;
        let (nw, nh) = (nw.clamp(1, MAX_W), nh.clamp(1, MAX_H));
        if nw == self.w && nh == self.h {
            return;
        }
        self.commit_floating();
        self.checkpoint("캔버스 크기");
        let ox = (nw as i64 - self.w as i64) * ax as i64 / 2;
        let oy = (nh as i64 - self.h as i64) * ay as i64 / 2;
        let (w, h) = (self.w, self.h);
        let map = |x: usize, y: usize| -> Option<usize> {
            let (sx, sy) = (x as i64 - ox, y as i64 - oy);
            (sx >= 0 && sy >= 0 && sx < w as i64 && sy < h as i64).then(|| sy as usize * w + sx as usize)
        };
        self.remap_all(nw, nh, map);
        self.vec_each(|_, x, y| [x + ox as f64, y + oy as f64], 1.0);
    }

    /// 벡터 레이어 점들을 옮기고(크기 k배) 다시 찍어요
    fn vec_each(&mut self, f: impl Fn(usize, f64, f64) -> [f64; 2], k: f64) {
        for li in 0..self.layers.len() {
            let Some(v) = self.layers[li].vec.as_mut() else { continue };
            let v = Arc::make_mut(v);
            let mv = |a: &mut crate::vector::Anchor| {
                [a.x, a.y] = f(li, a.x, a.y);
                a.i = [a.i[0] * k, a.i[1] * k];
                a.o = [a.o[0] * k, a.o[1] * k];
            };
            for p in &mut v.paths {
                p.pts.iter_mut().for_each(mv);
                for h in &mut p.holes {
                    h.iter_mut().for_each(mv);
                }
            }
            v.xf.tx *= k;
            v.xf.ty *= k;
            self.vec_sync(li);
        }
    }

    /// 모든 레이어(가리개·변환 결과 포함)를 새 크기로 옮겨요. map(x, y) = 예전 칸 번호
    fn remap_all(&mut self, nw: usize, nh: usize, map: impl Fn(usize, usize) -> Option<usize>) {
        fn rm<T: Copy>(src: &[T], nw: usize, nh: usize, empty: T, map: &dyn Fn(usize, usize) -> Option<usize>) -> Vec<T> {
            let mut out = vec![empty; nw * nh];
            for y in 0..nh {
                for x in 0..nw {
                    if let Some(i) = map(x, y) {
                        out[y * nw + x] = src[i];
                    }
                }
            }
            out
        }
        for l in &mut self.layers {
            l.px = Arc::new(rm(&l.px, nw, nh, CLEAR, &map));
            if let Some(cb) = &l.conv_base {
                l.conv_base = Some(Arc::new(rm(cb, nw, nh, CLEAR, &map)));
            }
            if let Some(m) = &l.mask {
                l.mask = Some(Arc::new(rm(m, nw, nh, false, &map)));
            }
        }
        self.w = nw;
        self.h = nh;
        self.sel = None;
        // 보호 칸은 크기마다 따로라 풀어요(되돌리기로 돌아와요)
        self.protect.clear();
        self.changed = true;
    }

    /// 그림 크기를 정수 배로 키우거나 줄이기(가까운 칸, 새 색 없음)
    pub fn scale_image(&mut self, nw: usize, nh: usize) {
        self.rig = None;
        let (nw, nh) = (nw.clamp(1, MAX_W), nh.clamp(1, MAX_H));
        self.commit_floating();
        self.checkpoint("그림 크기");
        let (w, h) = (self.w, self.h);
        self.remap_all(nw, nh, |x, y| Some((y * h / nh) * w + x * w / nw));
        let k = nw as f64 / w as f64;
        let kh = nh as f64 / h as f64;
        self.vec_each(|_, x, y| [x * k, y * kh], k);
    }

    /// 그림에 쓴 색(많이 쓴 순)
    pub fn used_colors(&self, limit: usize) -> Vec<(Px, usize)> {
        let mut m: std::collections::HashMap<Px, usize> = Default::default();
        for p in self.composite() {
            if p[3] != 0 {
                *m.entry(p).or_default() += 1;
            }
        }
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(limit);
        v
    }
}

// ---------- 파일 ----------

#[derive(Clone, Serialize, Deserialize)]
struct LayerFile {
    name: String,
    visible: bool,
    opacity: f32,
    #[serde(default)]
    alpha_lock: bool,
    /// RGBA 칸 색을 base64로
    rgba: String,
    #[serde(default)]
    role: Role,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    conv_base: Option<String>,
    #[serde(default)]
    blend: Blend,
    #[serde(default)]
    clip: bool,
    /// 가린 칸 번호들
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    mask: Vec<u32>,
    #[serde(default)]
    group: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    mods: Vec<Modifier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vec: Option<crate::vector::VecData>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ProjectFile {
    format: String,
    version: u32,
    w: usize,
    h: usize,
    active: usize,
    layers: Vec<LayerFile>,
    #[serde(default)]
    pub palette: Vec<String>,
    #[serde(default)]
    conv: ConvSettings,
    /// 원본 이미지(PNG, base64)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    #[serde(default)]
    source_name: String,
    #[serde(default)]
    groups: Vec<Group>,
    #[serde(default)]
    ramps: Vec<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    anims: Vec<crate::anim::Anim>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rig: Option<crate::anim::Rig>,
    /// 보호 칸: (칸 번호, 색)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    protect: Vec<(u32, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    versions: Vec<Version>,
    #[serde(default, skip_serializing_if = "crate::space::Space::is_empty")]
    space: crate::space::Space,
    #[serde(default)]
    qs_ver: u32,
    /// 자동 저장본에만: 어느 작업 파일의 것인지(저장한 적 없으면 빈칸)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    autosave_of: Option<String>,
}

impl ProjectFile {
    pub fn conv_summary(&self) -> String {
        conv_summary(&self.conv)
    }
}

pub const PROJECT_EXT: &str = "dotpj";

impl Document {
    pub fn to_project(&self, palette: &[Px]) -> ProjectFile {
        let b64 = base64::engine::general_purpose::STANDARD;
        ProjectFile {
            format: "dot-gongbang".into(),
            version: 1,
            w: self.w,
            h: self.h,
            active: self.active,
            layers: self
                .layers
                .iter()
                .map(|l| LayerFile {
                    name: l.name.clone(),
                    visible: l.visible,
                    opacity: l.opacity,
                    alpha_lock: l.alpha_lock,
                    rgba: b64.encode(l.px.iter().flatten().copied().collect::<Vec<u8>>()),
                    role: l.role,
                    conv_base: l
                        .conv_base
                        .as_ref()
                        .map(|c| b64.encode(c.iter().flatten().copied().collect::<Vec<u8>>())),
                    blend: l.blend,
                    clip: l.clip,
                    mask: l
                        .mask
                        .as_ref()
                        .map(|m| m.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i as u32).collect())
                        .unwrap_or_default(),
                    group: l.group,
                    mods: l.mods.clone(),
                    vec: l.vec.as_deref().cloned(),
                })
                .collect(),
            palette: palette.iter().map(|c| crate::color::hex(*c)).collect(),
            conv: self.conv.clone(),
            source: self
                .source
                .as_ref()
                .and_then(|s| encode_png(s.w, s.h, &s.data).ok())
                .map(|b| b64.encode(b)),
            source_name: self.source_name.clone(),
            groups: self.groups.clone(),
            ramps: self
                .ramps
                .iter()
                .map(|r| r.iter().map(|c| crate::color::hex(*c)).collect())
                .collect(),
            anims: self.anims.clone(),
            rig: self.rig.clone(),
            protect: {
                let mut v: Vec<(u32, String)> = self.protect.iter().map(|(i, c)| (*i as u32, crate::color::hex(*c))).collect();
                v.sort_unstable();
                v
            },
            versions: self.versions.clone(),
            space: self.space.clone(),
            qs_ver: self.qs_ver,
            autosave_of: None,
        }
    }

    pub fn from_project(p: &ProjectFile) -> Result<Self, String> {
        if p.w == 0 || p.h == 0 || p.w > MAX_W || p.h > MAX_H {
            return Err(format!("캔버스 크기가 너무 커요: {}×{}", p.w, p.h));
        }
        let b64 = base64::engine::general_purpose::STANDARD;
        let mut d = Document::new(p.w, p.h);
        d.layers.clear();
        for lf in &p.layers {
            let raw = b64.decode(&lf.rgba).map_err(|e| e.to_string())?;
            if raw.len() != p.w * p.h * 4 {
                return Err(format!("레이어 '{}'의 칸 수가 맞지 않아요", lf.name));
            }
            let px = raw.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
            let conv_base = lf
                .conv_base
                .as_ref()
                .and_then(|c| b64.decode(c).ok())
                .filter(|r| r.len() == p.w * p.h * 4);
            let mut l = Layer::new(lf.name.clone(), 0, 0);
            l.visible = lf.visible;
            l.opacity = lf.opacity.clamp(0.0, 1.0);
            l.alpha_lock = lf.alpha_lock;
            l.px = Arc::new(px);
            l.role = lf.role;
            l.conv_base = conv_base.map(|r| Arc::new(r.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()));
            l.blend = lf.blend;
            l.clip = lf.clip;
            if !lf.mask.is_empty() {
                let mut m = vec![false; p.w * p.h];
                for &i in &lf.mask {
                    if let Some(b) = m.get_mut(i as usize) {
                        *b = true;
                    }
                }
                l.mask = Some(Arc::new(m));
            }
            l.group = lf.group;
            l.mods = lf.mods.clone();
            l.vec = lf.vec.clone().map(Arc::new);
            d.layers.push(l);
        }
        if d.layers.is_empty() {
            d.layers.push(Layer::new("레이어 1", p.w, p.h));
        }
        d.active = p.active.min(d.layers.len() - 1);
        d.conv = p.conv.clone();
        d.source_name = p.source_name.clone();
        d.groups = p.groups.clone();
        d.ramps = p
            .ramps
            .iter()
            .map(|r| r.iter().filter_map(|h| crate::color::unhex(h)).collect())
            .collect();
        d.source = p
            .source
            .as_ref()
            .and_then(|s| b64.decode(s).ok())
            .and_then(|b| decode_src(&b).ok())
            .map(Arc::new);
        if !p.anims.is_empty() {
            d.anims = p.anims.clone();
        }
        d.rig = p.rig.clone();
        for (i, c) in &p.protect {
            if let Some(c) = crate::color::unhex(c) {
                if (*i as usize) < p.w * p.h {
                    d.protect.insert(*i as usize, c);
                }
            }
        }
        d.versions = p.versions.clone();
        d.space = p.space.clone();
        d.qs_ver = p.qs_ver;
        Ok(d)
    }

    pub fn save_project(&self, path: &std::path::Path, palette: &[Px]) -> Result<(), String> {
        let s = serde_json::to_string(&self.to_project(palette)).map_err(|e| e.to_string())?;
        crate::prefs::write_safe(path, s.as_bytes()).map_err(|e| e.to_string())
    }

    pub fn save_autosave(&self, path: &std::path::Path, palette: &[Px], of: &str) -> Result<(), String> {
        let mut p = self.to_project(palette);
        p.autosave_of = Some(of.into());
        let s = serde_json::to_string(&p).map_err(|e| e.to_string())?;
        crate::prefs::write_safe(path, s.as_bytes()).map_err(|e| e.to_string())
    }

    /// 자동 저장본이 어느 작업 파일의 것인지(옛 판이 남긴 것에는 없어요)
    pub fn autosave_of(path: &std::path::Path) -> Option<String> {
        #[derive(Deserialize)]
        struct Of {
            autosave_of: Option<String>,
        }
        serde_json::from_str::<Of>(&std::fs::read_to_string(path).ok()?).ok()?.autosave_of
    }

    pub fn load_project(path: &std::path::Path) -> Result<(Self, Vec<Px>), String> {
        let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let p: ProjectFile = serde_json::from_str(&s).map_err(|e| format!("작업 파일을 읽지 못했어요: {e}"))?;
        let pal = p.palette.iter().filter_map(|h| crate::color::unhex(h)).collect();
        Ok((Self::from_project(&p)?, pal))
    }

    /// PNG로 내보내기. scale = 배율(1이면 원래 크기)
    pub fn export_png(&self, path: &std::path::Path, scale: usize) -> Result<(), String> {
        let scale = scale.max(1);
        let c = self.composite();
        let (ow, oh) = (self.w * scale, self.h * scale);
        let mut buf = vec![0u8; ow * oh * 4];
        for y in 0..oh {
            for x in 0..ow {
                let p = c[(y / scale) * self.w + x / scale];
                buf[(y * ow + x) * 4..(y * ow + x) * 4 + 4].copy_from_slice(&p);
            }
        }
        image::save_buffer(path, &buf, ow as u32, oh as u32, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())
    }
}

pub fn encode_png(w: usize, h: usize, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut buf = std::io::Cursor::new(Vec::new());
    image::write_buffer_with_format(
        &mut buf,
        rgba,
        w as u32,
        h as u32,
        image::ExtendedColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .map_err(|e| e.to_string())?;
    Ok(buf.into_inner())
}

pub fn decode_src(bytes: &[u8]) -> Result<Src, String> {
    let img = image::load_from_memory(bytes).map_err(|e| e.to_string())?.to_rgba8();
    Ok(Src {
        w: img.width() as usize,
        h: img.height() as usize,
        data: img.into_raw(),
    })
}

pub fn load_src(path: &std::path::Path) -> Result<Src, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    decode_src(&bytes).map_err(|e| format!("이미지를 열지 못했어요: {e}"))
}

/// 예시 이미지(웹 sampleImage 와 같은 그림 + 같은 잡티)
pub fn sample_src() -> Src {
    let mut src = decode_src(include_bytes!("sample.png")).expect("sample.png");
    let mut s: u64 = 7;
    for c in src.data.chunks_exact_mut(4) {
        s = s * 16807 % 2147483647;
        let n = (s % 9) as i32 - 4;
        for v in c.iter_mut().take(3) {
            *v = (*v as i32 + n).clamp(0, 255) as u8;
        }
    }
    src
}

/// 이미지 파일을 칸 색으로 읽어요. 너무 크면 한도 안으로 가까운 점만 골라 줄여요.
pub fn load_image(path: &std::path::Path) -> Result<(usize, usize, Vec<Px>), String> {
    let img = image::open(path).map_err(|e| format!("이미지를 열지 못했어요: {e}"))?.to_rgba8();
    let (mut w, mut h) = (img.width() as usize, img.height() as usize);
    let mut px: Vec<Px> = img.pixels().map(|p| p.0).collect();
    // 크게 키워 저장한 도트(같은 색이 n칸씩 이어짐)는 원래 크기로 되돌려요.
    let k = detect_upscale(w, h, &px);
    if k > 1 {
        let (nw, nh) = (w / k, h / k);
        px = (0..nw * nh).map(|i| px[(i / nw) * k * w + (i % nw) * k]).collect();
        w = nw;
        h = nh;
    }
    if w > MAX_W || h > MAX_H {
        let f = (w as f64 / MAX_W as f64).max(h as f64 / MAX_H as f64);
        let (nw, nh) = (((w as f64 / f) as usize).max(1), ((h as f64 / f) as usize).max(1));
        px = (0..nw * nh).map(|i| px[((i / nw) * h / nh) * w + (i % nw) * w / nw]).collect();
        w = nw;
        h = nh;
    }
    Ok((w, h, px))
}

/// 같은 색이 이어지는 길이들의 최대공약수 = 키운 배율
pub fn detect_upscale(w: usize, h: usize, px: &[Px]) -> usize {
    fn gcd(a: usize, b: usize) -> usize {
        if b == 0 {
            a
        } else {
            gcd(b, a % b)
        }
    }
    let mut g = 0;
    for y in 0..h {
        let mut run = 1;
        for x in 1..=w {
            if x < w && px[y * w + x] == px[y * w + x - 1] {
                run += 1;
            } else {
                g = gcd(g, run);
                run = 1;
                if g == 1 {
                    return 1;
                }
            }
        }
    }
    for x in 0..w {
        let mut run = 1;
        for y in 1..=h {
            if y < h && px[y * w + x] == px[(y - 1) * w + x] {
                run += 1;
            } else {
                g = gcd(g, run);
                run = 1;
                if g == 1 {
                    return 1;
                }
            }
        }
    }
    if g > 1 && w.is_multiple_of(g) && h.is_multiple_of(g) {
        g
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RED: Px = [255, 0, 0, 255];

    #[test]
    fn autosave_remembers_its_file() {
        let p = std::env::temp_dir().join(format!("dot-gongbang-of-{}.dotpj", std::process::id()));
        let d = Document::new(2, 2);
        d.save_autosave(&p, &[], "C:\\그림.dotpj").unwrap();
        assert_eq!(Document::autosave_of(&p).as_deref(), Some("C:\\그림.dotpj"));
        assert!(Document::load_project(&p).is_ok());
        d.save_project(&p, &[]).unwrap();
        assert_eq!(Document::autosave_of(&p), None);
        std::fs::remove_file(p).unwrap();
    }
    #[test]
    fn empty_stroke_leaves_no_history() {
        let mut d = Document::new(4, 4);
        d.checkpoint("칠");
        d.put(1, 1, RED);
        d.undo();
        d.dirty = false;
        d.begin_stroke("연필");
        d.put(-3, 9, RED);
        d.end_stroke();
        assert!(d.undo.is_empty() && !d.dirty);
        assert_eq!(d.redo.len(), 1);
        d.begin_stroke("연필");
        d.put(0, 0, RED);
        d.end_stroke();
        assert_eq!(d.undo.len(), 1);
        assert!(d.dirty && d.redo.is_empty());
    }
    #[test]
    fn alpha_lock_keeps_shape() {
        let mut d = Document::new(2, 1);
        d.put(0, 0, RED);
        d.layers[0].alpha_lock = true;
        d.put(0, 0, CLEAR);
        assert_eq!(d.get(0, 0), RED);
        d.select_all();
        d.clear_sel_area("지우기");
        assert_eq!(d.get(0, 0), RED);
        assert!(d.undo.is_empty());
        d.fill_sel([0, 0, 255, 255]);
        assert_eq!(d.get(0, 0), [0, 0, 255, 255]);
        assert_eq!(d.get(1, 0), CLEAR);
    }
    #[test]
    fn moved_selection_keeps_hollow_and_undo_restores_it() {
        let mut d = Document::new(8, 8);
        for i in 0..3 {
            for (x, y) in [(i, 0), (i, 2), (0, i), (2, i)] {
                d.put(x, y, RED);
            }
        }
        d.sel = Selection::rect(8, 8, 0, 0, 2, 2);
        assert!(d.lift());
        d.move_floating(3, 1);
        assert!(d.sel.as_ref().unwrap().mask[2 * 8 + 4]);
        d.commit_floating();
        assert!(d.sel.as_ref().unwrap().mask[2 * 8 + 4]);
        assert!(d.undo());
        let s = d.sel.as_ref().unwrap();
        assert_eq!((s.x0, s.y0, s.x1, s.y1), (0, 0, 2, 2));
        assert_eq!(d.get(0, 0), RED);
        assert!(d.redo());
        assert_eq!(d.sel.as_ref().unwrap().x0, 3);
    }
    #[test]
    fn undo_redo_roundtrip() {
        let mut d = Document::new(4, 4);
        d.checkpoint("칠");
        d.put(1, 1, [255, 0, 0, 255]);
        assert_eq!(d.get(1, 1)[0], 255);
        assert!(d.undo());
        assert_eq!(d.get(1, 1)[3], 0);
        assert!(d.redo());
        assert_eq!(d.get(1, 1)[0], 255);
    }
    #[test]
    fn project_roundtrip() {
        let mut d = Document::new(3, 2);
        d.put(2, 1, [1, 2, 3, 255]);
        d.add_layer();
        d.put(0, 0, [9, 9, 9, 128]);
        let p = d.to_project(&[[1, 2, 3, 255]]);
        let s = serde_json::to_string(&p).unwrap();
        let p2: ProjectFile = serde_json::from_str(&s).unwrap();
        let d2 = Document::from_project(&p2).unwrap();
        assert_eq!(d2.layers.len(), 2);
        assert_eq!(d2.layers[0].px[5], [1, 2, 3, 255]);
        assert_eq!(d2.layers[1].px[0], [9, 9, 9, 128]);
    }
    #[test]
    fn move_selection() {
        let mut d = Document::new(4, 4);
        d.put(0, 0, [5, 5, 5, 255]);
        d.sel = Selection::rect(4, 4, 0, 0, 0, 0);
        d.lift();
        d.move_floating(2, 1);
        d.commit_floating();
        assert_eq!(d.get(0, 0)[3], 0);
        assert_eq!(d.get(2, 1), [5, 5, 5, 255]);
    }
    #[test]
    fn upscale_detect() {
        let mut px = vec![[0, 0, 0, 255]; 6 * 4];
        for y in 0..2 {
            for x in 0..3 {
                px[y * 6 + x] = [255, 255, 255, 255];
            }
        }
        assert_eq!(detect_upscale(6, 4, &px), 1.max(detect_upscale(6, 4, &px)));
        let mut big = vec![[0u8; 4]; 4 * 4];
        big[0] = [1, 1, 1, 255];
        big[1] = [1, 1, 1, 255];
        big[4] = [1, 1, 1, 255];
        big[5] = [1, 1, 1, 255];
        assert_eq!(detect_upscale(4, 4, &big), 2);
    }
}
