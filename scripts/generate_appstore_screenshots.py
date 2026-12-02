#!/usr/bin/env python3
"""Generate Apple App Store & Google Play Store screenshots and Feature Graphic.

Outputs (all verified opaque RGB PNGs, zero alpha channel):
  Apple App Store:
    docs/app-store/screenshots/iphone/01..05-*.png  (1290 x 2796)
    docs/app-store/screenshots/ipad/01..05-*.png    (2064 x 2752)
    docs/app-store/screenshots/macos/01..05-*.png   (2560 x 1600)
  Google Play Store:
    docs/play-store/feature-graphic-1024x500.png    (1024 x 500)
    docs/play-store/screenshots/phone/01..05-*.png  (1080 x 1920)
    docs/play-store/screenshots/tablet/01..04-*.png (1600 x 2560)

Requires google-chrome and Pillow. Logo: assets/lexora-logo-1024.png
"""
import base64, os, pathlib, subprocess, tempfile
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
APPLE_OUT = ROOT / "docs/app-store/screenshots"
PLAY_OUT = ROOT / "docs/play-store"
LOGO = "data:image/png;base64," + base64.b64encode((ROOT / "assets/lexora-logo-1024.png").read_bytes()).decode()

CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:'Noto Sans CJK KR','Noto Sans CJK JP','Noto Sans',sans-serif;color:#0f172a;-webkit-font-smoothing:antialiased}
.bg{position:absolute;inset:0;background:linear-gradient(160deg,#eaf1ff 0%,#ffffff 55%,#dce8ff 100%)}
.brand{display:flex;align-items:center;gap:12px;font-weight:800;color:#12469a;letter-spacing:2px}
.brand img{border-radius:11px;box-shadow:0 4px 14px rgba(18,70,154,.16)}
h1{font-weight:800;line-height:1.22;color:#0b2a63}
p.sub{color:#475569;line-height:1.45}
.screen{background:#f6f8fc;overflow:hidden;position:relative}
.bar{background:#e9eef7;border-radius:12px;padding:11px 14px;color:#334155;display:flex;gap:10px;align-items:center;font-size:15px}
.card{background:#fff;border-radius:14px;padding:13px 15px;margin-top:11px;border:1px solid #e2e8f0}
.card b{font-size:16px}
.tag{display:inline-block;font-size:11px;font-weight:700;color:#12469a;background:#e0eaff;border-radius:99px;padding:2px 8px}
.tag.g{color:#166534;background:#dcfce7}.tag.o{color:#b45309;background:#fef3c7}
.mut{color:#64748b;font-size:13px;margin-top:4px;line-height:1.45}
.chip{display:inline-block;background:#f1f5f9;border:1px solid #e2e8f0;color:#334155;border-radius:7px;padding:3px 8px;font-size:12px;margin:6px 6px 0 0;font-weight:500}
.chip.w{background:#fff7ed;border-color:#fed7aa;color:#b45309;font-weight:600}
.h{font-size:11px;font-weight:700;color:#64748b;margin:14px 4px 0;text-transform:uppercase;letter-spacing:.6px}
.row{display:flex;justify-content:space-between;align-items:center;gap:8px}
.btn{background:#12469a;color:#fff;border-radius:12px;padding:11px;text-align:center;font-weight:700;margin-top:10px;font-size:14px}
.btn.l{background:#e0eaff;color:#12469a}
.tabs{position:absolute;bottom:40px;left:0;right:0;display:flex;justify-content:space-around;background:#fff;border-top:1px solid #e2e8f0;padding:10px 0 22px;font-size:11px;color:#64748b;font-weight:600}
.tabs .on{color:#12469a}
.big{font-size:23px;font-weight:800;color:#0b2a63}
.dot{display:inline-block;width:7px;height:7px;border-radius:50%;margin-right:5px;vertical-align:middle}
.graph-box{background:#f8fafc;border:1px solid #e2e8f0;border-radius:14px;margin-top:11px;overflow:hidden}
.graph-hdr{background:#fff;padding:7px 12px;border-bottom:1px solid #e2e8f0;display:flex;justify-content:space-between;align-items:center;font-size:12px}
"""

def search(q):
    return f'<div class="bar">⌕ <span style="color:#0f172a;font-weight:600">{q}</span></div>'

def ego_svg():
    return '''<div class="graph-box">
<div class="graph-hdr"><span style="font-weight:600;color:#0f172a">Concept Graph <span style="color:#64748b;font-weight:400">· 5 links</span></span><span style="color:#12469a;font-weight:600">1-Hop · 2-Hop</span></div>
<svg viewBox="0 0 360 142" style="width:100%;height:142px;display:block">
  <path d="M 148 71 C 122 71, 122 42, 98 42" fill="none" stroke="#cbd5e1" stroke-width="1.15"/>
  <path d="M 148 71 C 122 71, 122 100, 98 100" fill="none" stroke="#cbd5e1" stroke-width="1.15"/>
  <path d="M 218 71 C 244 71, 244 30, 266 30" fill="none" stroke="#cbd5e1" stroke-width="1.15"/>
  <path d="M 218 71 C 244 71, 244 71, 266 71" fill="none" stroke="#cbd5e1" stroke-width="1.15"/>
  <path d="M 218 71 C 244 71, 244 112, 266 112" fill="none" stroke="#cbd5e1" stroke-width="1.15"/>
  <circle cx="98" cy="42" r="2.2" fill="#2563eb"/><circle cx="98" cy="100" r="2.2" fill="#2563eb"/>
  <circle cx="266" cy="30" r="2.2" fill="#0d9488"/><circle cx="266" cy="71" r="2.2" fill="#7c3aed"/><circle cx="266" cy="112" r="2.2" fill="#0d9488"/>
  <text x="122" y="53" text-anchor="middle" font-size="10" fill="#64748b">is a</text>
  <text x="122" y="96" text-anchor="middle" font-size="10" fill="#64748b">part of</text>
  <text x="242" y="45" text-anchor="middle" font-size="10" fill="#64748b">depends</text>
  <text x="242" y="68" text-anchor="middle" font-size="10" fill="#64748b">used for</text>
  <text x="242" y="101" text-anchor="middle" font-size="10" fill="#64748b">related</text>
  <rect x="148" y="56" width="70" height="30" rx="15" fill="#eaf1ff" stroke="#12469a" stroke-width="1.35"/>
  <circle cx="161" cy="71" r="3.2" fill="#12469a"/><text x="187" y="75" text-anchor="middle" font-size="12" font-weight="700" fill="#0f172a">ECMP</text>
  <rect x="12" y="28" width="86" height="28" rx="14" fill="#fff" stroke="#cbd5e1"/><circle cx="24" cy="42" r="2.8" fill="#6366f1"/><text x="60" y="46" text-anchor="middle" font-size="11" font-weight="500" fill="#0f172a">Routing</text>
  <rect x="12" y="86" width="86" height="28" rx="14" fill="#fff" stroke="#cbd5e1"/><circle cx="24" cy="100" r="2.8" fill="#2563eb"/><text x="60" y="104" text-anchor="middle" font-size="11" font-weight="500" fill="#0f172a">Leaf-Spine</text>
  <rect x="266" y="16" width="82" height="28" rx="14" fill="#fff" stroke="#cbd5e1"/><circle cx="278" cy="30" r="2.8" fill="#0d9488"/><text x="312" y="34" text-anchor="middle" font-size="11" font-weight="500" fill="#0f172a">Hashing</text>
  <rect x="266" y="57" width="82" height="28" rx="14" fill="#fff" stroke="#cbd5e1"/><circle cx="278" cy="71" r="2.8" fill="#7c3aed"/><text x="312" y="75" text-anchor="middle" font-size="11" font-weight="500" fill="#0f172a">Path Dist.</text>
  <rect x="266" y="98" width="82" height="28" rx="14" fill="#fff" stroke="#cbd5e1"/><circle cx="278" cy="112" r="2.8" fill="#0d9488"/><text x="312" y="116" text-anchor="middle" font-size="11" font-weight="500" fill="#0f172a">LB</text>
</svg></div>'''

def fork_svg():
    return '''<div class="graph-box">
<div class="graph-hdr"><span style="font-weight:600;color:#b45309">Sense Fork · 4 senses</span><span style="color:#64748b">도메인 맥락 선택</span></div>
<svg viewBox="0 0 360 144" style="width:100%;height:144px;display:block">
  <path d="M 96 72 C 122 72, 122 24, 146 24" fill="none" stroke="#cbd5e1" stroke-width="1.15"/>
  <path d="M 96 72 C 122 72, 122 56, 146 56" fill="none" stroke="#cbd5e1" stroke-width="1.15"/>
  <path d="M 96 72 C 122 72, 122 88, 146 88" fill="none" stroke="#cbd5e1" stroke-width="1.15"/>
  <path d="M 96 72 C 122 72, 122 120, 146 120" fill="none" stroke="#cbd5e1" stroke-width="1.15"/>
  <rect x="10" y="57" width="86" height="30" rx="15" fill="#eaf1ff" stroke="#12469a" stroke-width="1.3"/>
  <text x="53" y="76" text-anchor="middle" font-size="12" font-weight="700" fill="#0f172a">Alignment</text>
  <rect x="148" y="10" width="200" height="26" rx="13" fill="#fff" stroke="#cbd5e1"/><circle cx="161" cy="23" r="2.8" fill="#6366f1"/><text x="172" y="27" font-size="11" fill="#64748b">AI / ML</text><text x="242" y="27" font-size="11" font-weight="600" fill="#0f172a">가치 정렬</text>
  <rect x="148" y="42" width="200" height="26" rx="13" fill="#fff" stroke="#cbd5e1"/><circle cx="161" cy="55" r="2.8" fill="#2563eb"/><text x="172" y="59" font-size="11" fill="#64748b">Business</text><text x="242" y="59" font-size="11" font-weight="600" fill="#0f172a">정합성 · 일치</text>
  <rect x="148" y="74" width="200" height="26" rx="13" fill="#fff" stroke="#cbd5e1"/><circle cx="161" cy="87" r="2.8" fill="#0d9488"/><text x="172" y="91" font-size="11" fill="#64748b">Engineering</text><text x="242" y="91" font-size="11" font-weight="600" fill="#0f172a">축 맞춤</text>
  <rect x="148" y="106" width="200" height="26" rx="13" fill="#fff" stroke="#cbd5e1"/><circle cx="161" cy="119" r="2.8" fill="#64748b"/><text x="172" y="123" font-size="11" fill="#64748b">General</text><text x="242" y="123" font-size="11" font-weight="600" fill="#0f172a">배열 · 정렬</text>
</svg></div>'''

def s_lookup():
    return search("ECMP") + '''
<div class="card"><div class="row"><span><i class="dot" style="background:#2563eb"></i><b>ECMP</b> <span class="mut">Equal-Cost Multi-Path</span></span><span class="tag">Networking</span></div>
<div style="margin-top:6px;font-weight:600;font-size:14px">[ko] 동일 비용 다중 경로</div>
<div class="mut">동일 비용의 여러 경로로 트래픽을 분산하는 라우팅 방식</div></div>''' + ego_svg() + '''
<div class="card"><div class="row"><span class="tag g">Verified</span><span class="mut" style="margin-top:0">IT · Networking · AI Pack</span></div></div>'''

def s_poly():
    return search("Alignment") + fork_svg() + '''
<div class="card"><div class="row"><span><i class="dot" style="background:#6366f1"></i><b>Alignment (AI)</b></span><span class="tag">AI / ML</span></div>
<div class="mut">[ko] 가치 정렬 — 모델을 인간의 의도·안전 기준에 맞추는 과정</div>
<div><span class="chip w">≠ Alignment (Business)</span></div></div>
<div class="card"><div class="row"><span><i class="dot" style="background:#db2777"></i><b>피고인 · 피고</b></span><span class="tag">Law</span></div>
<div class="mut">형사 defendant (피고인) vs 민사 defendant (피고) 자동 구분</div></div>'''

def s_detail():
    return '''<div class="card" style="margin-top:0"><div class="row"><span class="big">진통제</span><span class="tag">Medicine</span></div>
<div class="mut">통증을 완화하는 약물 · is a: 약 · ≠ 항생제</div></div>
<div class="h">맥락별 번역 후보 · ★ 개인 선호</div>
<div class="card"><div class="row"><b>★ painkiller</b><span class="tag o">환자 설명</span></div></div>
<div class="card"><div class="row"><b>analgesic</b><span class="tag">의료진 간</span></div></div>
<div class="card"><div class="row"><b>痛み止め</b><span class="tag">ja</span></div></div>
<div class="card"><div class="row"><b>обезболивающее</b><span class="tag">ru</span></div></div>
<div class="h">출처 · 신뢰도</div>
<div class="card"><span class="tag g">Verified</span> <span class="mut">Medical Interpreting Pack (4-Language)</span></div>'''

def s_docs():
    return '''<div class="row" style="margin-bottom:4px"><span class="big">Documents</span><span class="tag g">100% Offline</span></div>
<div class="btn">＋ PDF / TXT 가져오기</div>
<div class="card"><b>AI Cluster Networking Brief.pdf</b><div class="mut">14 pages · 신규 2개 + 기존 3개 자동 연결 ✓</div>
<svg viewBox="0 0 340 84" style="width:100%;height:84px;display:block;margin-top:8px">
  <path d="M 104 24 C 150 24, 185 24, 232 24" fill="none" stroke="#7c3aed" stroke-width="1.2" stroke-dasharray="3,3"/>
  <path d="M 104 62 C 150 62, 185 62, 232 62" fill="none" stroke="#7c3aed" stroke-width="1.2" stroke-dasharray="3,3"/>
  <text x="168" y="20" text-anchor="middle" font-size="10" fill="#7c3aed">auto-link</text>
  <text x="168" y="58" text-anchor="middle" font-size="10" fill="#7c3aed">auto-link</text>
  <rect x="6" y="10" width="98" height="26" rx="13" fill="#fff" stroke="#cbd5e1"/><circle cx="19" cy="23" r="2.8" fill="#7c3aed"/><text x="60" y="27" text-anchor="middle" font-size="11" font-weight="600">PFC · new</text>
  <rect x="6" y="48" width="98" height="26" rx="13" fill="#fff" stroke="#cbd5e1"/><circle cx="19" cy="61" r="2.8" fill="#7c3aed"/><text x="60" y="65" text-anchor="middle" font-size="11" font-weight="600">ECN · new</text>
  <rect x="234" y="10" width="98" height="26" rx="13" fill="#fff" stroke="#cbd5e1"/><circle cx="247" cy="23" r="2.8" fill="#16a34a"/><text x="288" y="27" text-anchor="middle" font-size="11" font-weight="600">RDMA</text>
  <rect x="234" y="48" width="98" height="26" rx="13" fill="#fff" stroke="#cbd5e1"/><circle cx="247" cy="61" r="2.8" fill="#16a34a"/><text x="288" y="65" text-anchor="middle" font-size="11" font-weight="600">ECMP</text>
</svg></div>
<div class="card"><b>Zero Trust Whitepaper.pdf</b><div class="mut">22 pages · 용어 9개 추출 · 분석 완료 ✓</div></div>
<div class="mut" style="margin-top:12px;text-align:center">🔒 문서는 기기 밖으로 전송되지 않습니다</div>'''

def s_settings():
    return '''<div class="big" style="margin-bottom:4px">Settings</div>
<div class="h">로컬 지식 베이스</div>
<div class="card"><div class="row"><span>Concepts (Nodes)</span><b>119+</b></div><div class="row mut"><span>SQLite 무결성</span><span class="tag g">OK</span></div></div>
<div class="h">백업 (iCloud Drive / Google Drive)</div>
<div class="btn">백업 내보내기 (.lexora-backup.json)</div><div class="btn l">백업 복원</div>
<div class="btn l">외부 도메인 지식 팩(.json) 가져오기</div>
<div class="h">개인정보 보호</div>
<div class="card"><b>100% 로컬 처리 · Data Not Collected</b><div class="mut">계정·클라우드 서버·추적 없이 기기 내부 SQLite에서만 동작합니다.</div></div>'''

SLIDES = [
    ("01-lookup-graph", "약어도 개념 관계도\n한 번의 검색으로", "오프라인 검색과 미니멀 Concept Graph로 즉시 파악", "Lookup", s_lookup),
    ("02-polysemy-fork", "다의어는 온톨로지로\n분야별 자동 분기", "Sense Fork로 도메인 맥락에 맞는 의미를 바로 선택", "Lookup", s_poly),
    ("03-concept-detail", "맥락별 번역 후보와\n나만의 ★ 선호 표현", "개인 선호가 검증된 원본 출처를 덮어쓰지 않습니다", "Library", s_detail),
    ("04-documents-pdf", "회의 PDF에서 용어를\n오프라인 자동 연결", "수동 입력 없이 신규 용어를 기존 지식 그래프에 연결", "Documents", s_docs),
    ("05-backup-privacy", "로컬 우선, 파일로\n안전하게 백업", "iCloud Drive · Google Drive에 직접 보관 및 복원", "Settings", s_settings),
]

def nl(t): return t.replace("\n", "<br>")

def mobile_frame(w, h, slide, scale, pad, top_ratio, is_android=False):
    _, title, sub, tab, fn = slide
    tabs = "".join(f'<span class="{"on" if t==tab else ""}">{t}</span>' for t in ["Lookup", "Library", "Documents", "Settings"])
    radius = "34px 34px 0 0" if is_android else "44px 44px 0 0"
    border = "#1e293b" if is_android else "#0f172a"
    return f'''<div class="bg"></div>
<div style="position:absolute;left:{pad}px;right:{pad}px;top:{pad*0.85}px">
<div class="brand" style="font-size:{20*scale}px"><img src="{LOGO}" style="width:{46*scale}px;height:{46*scale}px">LEXORA</div>
<h1 style="font-size:{40*scale}px;margin-top:{22*scale}px">{nl(title)}</h1>
<p class="sub" style="font-size:{18*scale}px;margin-top:{10*scale}px">{sub}</p></div>
<div class="screen" style="position:absolute;left:{pad}px;right:{pad}px;top:{h*top_ratio}px;bottom:-40px;border-radius:{radius};box-shadow:0 0 0 7px {border},0 26px 70px rgba(18,70,154,.30);padding:20px 20px 0;font-size:{15*scale}px">
{fn()}<div class="tabs" style="font-size:{12*scale}px">{tabs}</div></div>'''

def mac_frame(slide):
    _, title, sub, tab, fn = slide
    items = "".join(f'<div style="padding:10px 14px;border-radius:8px;margin:2px 0;{"background:#cfe0ff;color:#12469a;font-weight:700" if t==tab else "color:#334155"}">{t}</div>' for t in ["Lookup", "Library", "Documents", "Settings"])
    return f'''<div class="bg"></div>
<div style="position:absolute;left:50px;top:110px;width:380px">
<div class="brand" style="font-size:18px"><img src="{LOGO}" style="width:42px;height:42px">LEXORA</div>
<h1 style="font-size:32px;margin-top:24px">{nl(title)}</h1>
<p class="sub" style="font-size:14px;margin-top:12px">{sub}</p>
<p class="sub" style="font-size:13px;margin-top:24px;color:#12469a;font-weight:700">⌘K 로 어디서든 즉시 검색 · 100% 오프라인</p></div>
<div style="position:absolute;left:450px;top:64px;width:790px;height:672px;border-radius:14px;background:#fff;overflow:hidden;box-shadow:0 30px 80px rgba(18,70,154,.32),0 0 0 1px #cbd5e1;display:flex;flex-direction:column">
<div style="height:40px;background:#e5e9f2;display:flex;align-items:center;gap:8px;padding-left:16px"><i style="width:13px;height:13px;border-radius:50%;background:#ff5f57"></i><i style="width:13px;height:13px;border-radius:50%;background:#febc2e"></i><i style="width:13px;height:13px;border-radius:50%;background:#28c840"></i><span style="margin-left:270px;font-size:13px;font-weight:600;color:#475569">LEXORA</span></div>
<div style="display:flex;flex:1"><div style="width:205px;background:#eef2f9;padding:16px 12px;font-size:15px">{items}</div>
<div class="screen" style="flex:1;padding:18px 24px;font-size:15px">{fn()}</div></div></div>'''

def play_feature_graphic():
    return f'''<div class="bg"></div>
<div style="position:absolute;left:56px;top:72px;width:470px">
<div class="brand" style="font-size:22px"><img src="{LOGO}" style="width:54px;height:54px">LEXORA</div>
<h1 style="font-size:44px;margin-top:24px">통역사는 통역에만.<br>지식 연결은 LEXORA가.</h1>
<p class="sub" style="font-size:17px;margin-top:14px">100% 오프라인 지식 그래프 · 약어 · 다의어 분기 · PDF 자동 용어 추출</p>
<div style="margin-top:18px;display:flex;gap:8px;flex-wrap:wrap">
  <span class="tag">Local SQLite</span><span class="tag">Zero Account</span><span class="tag g">Data Not Collected</span>
</div></div>
<div style="position:absolute;right:48px;top:64px;width:430px;background:#fff;border-radius:18px;border:1px solid #cbd5e1;padding:16px;box-shadow:0 24px 56px rgba(18,70,154,.22)">
<div class="bar" style="font-size:14px">⌕ <span style="font-weight:700;color:#0f172a">ECMP</span> <span style="margin-left:auto" class="tag">Networking</span></div>
{ego_svg()}
<div style="margin-top:10px;font-size:13px;color:#475569;display:flex;justify-content:space-between"><span><b>동일 비용 다중 경로</b></span><span class="tag g">Verified</span></div>
</div>'''

def render(html, w, h, scale, out):
    full = f"<html><head><meta charset='utf-8'><style>{CSS}</style></head><body style='width:{w}px;height:{h}px;position:relative;overflow:hidden'>{html}</body></html>"
    with tempfile.NamedTemporaryFile("w", suffix=".html", delete=False) as f:
        f.write(full)
        tmp_path = f.name
    try:
        out.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run([
            "google-chrome", "--headless=new", "--no-sandbox", "--disable-gpu",
            "--disable-dev-shm-usage", "--hide-scrollbars",
            f"--force-device-scale-factor={scale}", f"--window-size={w},{h}",
            f"--screenshot={out}", "file://" + tmp_path
        ], check=True, capture_output=True, timeout=45)
        Image.open(out).convert("RGB").save(out)
    finally:
        if os.path.exists(tmp_path):
            os.remove(tmp_path)

def main():
    # Clean old filenames in apple screenshots so only current 5 slides exist per device
    for sub in ("iphone", "ipad", "macos"):
        d = APPLE_OUT / sub
        if d.exists():
            for old in d.glob("*.png"):
                old.unlink()

    for idx, s in enumerate(SLIDES):
        n = s[0]
        # Apple App Store
        render(mobile_frame(430, 932, s, 1.0, 32, 0.30, False), 430, 932, 3, APPLE_OUT / "iphone" / f"{n}.png")
        render(mobile_frame(1032, 1376, s, 1.5, 68, 0.33, False), 1032, 1376, 2, APPLE_OUT / "ipad" / f"{n}.png")
        render(mac_frame(s), 1280, 800, 2, APPLE_OUT / "macos" / f"{n}.png")

        # Google Play Store Phone (1080 x 1920 = 540x960 @2x)
        render(mobile_frame(540, 960, s, 1.08, 36, 0.31, True), 540, 960, 2, PLAY_OUT / "screenshots/phone" / f"{n}.png")
        # Google Play Store Tablet (1600 x 2560 = 800x1280 @2x, first 4 slides)
        if idx < 4:
            render(mobile_frame(800, 1280, s, 1.38, 58, 0.32, True), 800, 1280, 2, PLAY_OUT / "screenshots/tablet" / f"{n}.png")

    # Google Play Feature Graphic (1024 x 500)
    render(play_feature_graphic(), 1024, 500, 1, PLAY_OUT / "feature-graphic-1024x500.png")

    # Strict dimension + opaque RGB assertions
    checks = [
        (APPLE_OUT / "iphone", (1290, 2796), 5),
        (APPLE_OUT / "ipad", (2064, 2752), 5),
        (APPLE_OUT / "macos", (2560, 1600), 5),
        (PLAY_OUT / "screenshots/phone", (1080, 1920), 5),
        (PLAY_OUT / "screenshots/tablet", (1600, 2560), 4),
    ]
    for folder, size, expected in checks:
        files = sorted(folder.glob("*.png"))
        assert len(files) == expected, (folder, len(files))
        for p in files:
            im = Image.open(p)
            assert im.size == size and im.mode == "RGB", (p, im.size, im.mode)
    fg = Image.open(PLAY_OUT / "feature-graphic-1024x500.png")
    assert fg.size == (1024, 500) and fg.mode == "RGB", (fg.size, fg.mode)
    print("ALL APPLE & GOOGLE PLAY ASSETS VERIFIED OK")

if __name__ == "__main__":
    main()
