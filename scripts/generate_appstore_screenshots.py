#!/usr/bin/env python3
"""Generate App Store screenshots (HTML -> headless Chrome -> opaque RGB PNG).

Output: docs/app-store/screenshots/{iphone,ipad,macos}/NN-name.png
iPhone 1290x2796, iPad 2064x2752, macOS 2560x1600.
Requires google-chrome and Pillow. Logo: assets/lexora-logo-1024.png
"""
import base64, subprocess, tempfile, pathlib
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "docs/app-store/screenshots"
LOGO = "data:image/png;base64," + base64.b64encode((ROOT / "assets/lexora-logo-1024.png").read_bytes()).decode()

BLUE = "#12469a"

CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:'Noto Sans CJK KR','Noto Sans CJK JP','Noto Sans',sans-serif;color:#0f172a;-webkit-font-smoothing:antialiased}
.bg{position:absolute;inset:0;background:linear-gradient(160deg,#eaf1ff 0%,#ffffff 55%,#dce8ff 100%)}
.brand{display:flex;align-items:center;gap:12px;font-weight:800;color:#12469a;letter-spacing:2px}
.brand img{width:44px;height:44px;border-radius:10px}
h1{font-weight:800;line-height:1.25;color:#0b2a63}
p.sub{color:#475569;line-height:1.45}
.screen{background:#f6f8fc;overflow:hidden;position:relative}
.bar{background:#e9eef7;border-radius:12px;padding:12px 14px;color:#334155;display:flex;gap:10px;align-items:center}
.card{background:#fff;border-radius:16px;padding:14px 16px;margin-top:12px;box-shadow:0 1px 3px rgba(15,23,42,.1)}
.card b{font-size:17px}
.tag{display:inline-block;font-size:11px;font-weight:700;color:#12469a;background:#e0eaff;border-radius:6px;padding:2px 7px;margin-left:6px}
.tag.g{color:#166534;background:#dcfce7}.tag.o{color:#9a3412;background:#ffedd5}
.mut{color:#64748b;font-size:13px;margin-top:4px;line-height:1.4}
.chip{display:inline-block;background:#e0eaff;color:#12469a;border-radius:99px;padding:5px 12px;font-size:13px;margin:6px 6px 0 0;font-weight:600}
.warn{background:#fff1e0;color:#9a3412;border-radius:12px;padding:10px 14px;margin-top:12px;font-weight:700;font-size:14px}
.h{font-size:12px;font-weight:700;color:#64748b;margin:16px 4px 0;text-transform:uppercase;letter-spacing:.5px}
.row{display:flex;justify-content:space-between;align-items:center}
.btn{background:#12469a;color:#fff;border-radius:12px;padding:12px;text-align:center;font-weight:700;margin-top:12px;font-size:15px}
.btn.l{background:#e0eaff;color:#12469a}
.tabs{position:absolute;bottom:0;left:0;right:0;display:flex;justify-content:space-around;background:#fff;border-top:1px solid #e2e8f0;padding:10px 0 26px;font-size:11px;color:#64748b;font-weight:600}
.tabs .on{color:#12469a}
.big{font-size:26px;font-weight:800;color:#0b2a63}
"""

def search(q):
    return f'<div class="bar">🔍 <span style="color:#0f172a;font-weight:600">{q}</span></div>'

def s_lookup():
    return search("ECMP") + '''
<div class="h">Best match · 오프라인</div>
<div class="card"><div class="row"><b>ECMP</b><span class="tag">Networking</span></div>
<div class="big" style="margin-top:6px;font-size:20px">Equal-Cost Multi-Path</div>
<div class="mut">동일 비용 다중 경로 · 동일 비용의 여러 경로로 트래픽을 분산하는 라우팅 방식</div>
<div><span class="chip">Routing Mechanism</span><span class="chip">Load Balancing</span><span class="chip">Hashing</span><span class="chip">Leaf-Spine</span></div>
<div class="mut" style="margin-top:10px"><span class="tag g">Verified</span> LEXORA IT/Networking/AI Pack</div></div>
<div class="h">최근 검색</div>
<div class="card"><div class="row"><span>RDMA</span><span class="mut">Networking</span></div></div>
<div class="card"><div class="row"><span>진통제</span><span class="mut">Medical</span></div></div>'''

def s_poly():
    return search("Alignment") + '''
<div class="warn">⚠︎ 여러 의미 (4) — 도메인 맥락을 확인하세요</div>
<div class="card"><b>Alignment</b><span class="tag">AI / ML</span><div class="mut">가치 정렬 · 정렬 — 모델을 인간의 의도와 가치에 맞추는 것</div></div>
<div class="card"><b>Alignment</b><span class="tag">Business</span><div class="mut">정합성 · 일치 — 전략과 조직 목표의 방향 일치</div></div>
<div class="card"><b>Alignment</b><span class="tag">Engineering</span><div class="mut">정렬 · 축 맞춤 — 부품의 축·위치를 맞추는 것</div></div>
<div class="card"><b>Alignment</b><span class="tag">General</span><div class="mut">정렬 · 배치</div></div>'''

def s_detail():
    return '''<div class="card" style="margin-top:0"><div class="row"><span class="big">진통제</span><span class="tag">Medical</span></div>
<div class="mut">통증을 완화하는 약물</div></div>
<div class="h">맥락별 번역</div>
<div class="card"><div class="row"><b>★ painkiller</b><span class="tag o">환자 설명</span></div></div>
<div class="card"><div class="row"><b>analgesic</b><span class="tag">의료진 간</span></div></div>
<div class="card"><div class="row"><b>痛み止め</b><span class="tag">ja</span></div></div>
<div class="card"><div class="row"><b>обезболивающее</b><span class="tag">ru</span></div></div>
<div class="h">관련 개념</div>
<div><span class="chip">NSAID</span><span class="chip">아편유사제</span><span class="chip">통증</span></div>
<div class="h">출처 · 신뢰도</div>
<div class="card"><span class="tag g">Verified</span> <span class="mut">Medical Interpreting Pack</span></div>'''

def s_docs():
    return '''<div class="row" style="margin-bottom:4px"><span class="big">Documents</span></div>
<div class="btn">＋ PDF 가져오기</div>
<div class="card"><b>AI Cluster Networking Brief.pdf</b><div class="mut">용어 12개 추출 · 분석 완료 ✓</div>
<div><span class="chip">BGP</span><span class="chip">PFC</span><span class="chip">ECN</span><span class="chip">ECMP</span></div></div>
<div class="card"><b>Q4 Strategy Deck.pdf</b><div class="mut">용어 8개 추출 · 분석 완료 ✓</div>
<div><span class="chip">Alignment</span><span class="chip">KPI</span></div></div>
<div class="card"><b>Zero Trust Whitepaper.pdf</b><div class="mut">용어 9개 추출 · 분석 완료 ✓</div><div><span class="chip">ZTA</span><span class="chip">IAM</span></div></div>
<div class="mut" style="margin-top:14px;text-align:center">🔒 문서는 기기 밖으로 전송되지 않습니다</div>'''

def s_settings():
    return '''<div class="big" style="margin-bottom:4px">Settings</div>
<div class="h">지식 베이스</div>
<div class="card"><div class="row"><span>개념</span><b>119+</b></div><div class="row mut"><span>SQLite 무결성</span><span class="tag g">OK</span></div></div>
<div class="h">백업 (iCloud Drive / Google Drive)</div>
<div class="btn">백업 내보내기</div><div class="btn l">백업 복원</div>
<div class="btn l">외부 지식 팩(.json) 가져오기</div>
<div class="h">개인정보</div>
<div class="card"><span>100% 로컬 처리</span><div class="mut">계정·클라우드 서버 없이 기기 안에서 동작합니다.</div></div>'''

SLIDES = [
    ("01-lookup-ecmp", "약어도 전문용어도\n한 번의 검색으로", "오프라인에서 즉시 정의·번역·관련 개념까지", "Lookup", s_lookup),
    ("02-polysemy-alignment", "다의어는 분야별로\n자동 분리", "도메인 맥락에 맞는 의미를 바로 선택", "Lookup", s_poly),
    ("03-concept-detail", "맥락별 번역과\n나만의 선호 표현", "★ 선호 표현이 검증된 출처를 덮어쓰지 않습니다", "Library", s_detail),
    ("04-documents-pdf", "회의 PDF에서 용어를\n자동 추출", "입력 없이 지식이 쌓이고, 문서는 기기 안에서만", "Documents", s_docs),
    ("05-backup-privacy", "로컬 우선, 파일로\n안전하게 백업", "iCloud Drive · Google Drive에 직접 보관", "Settings", s_settings),
]

def nl(t): return t.replace("\n", "<br>")

def phone_like(w, h, slide, scale, pad):
    _, title, sub, tab, fn = slide
    tabs = "".join(f'<span class="{"on" if t==tab else ""}">{t}</span>' for t in ["Lookup", "Library", "Documents", "Settings"])
    return f'''<div class="bg"></div>
<div style="position:absolute;left:{pad}px;right:{pad}px;top:{pad*0.9}px">
<div class="brand" style="font-size:{22*scale}px"><img src="{LOGO}" style="width:{48*scale}px;height:{48*scale}px">LEXORA</div>
<h1 style="font-size:{44*scale}px;margin-top:{26*scale}px">{nl(title)}</h1>
<p class="sub" style="font-size:{19*scale}px;margin-top:{12*scale}px">{sub}</p></div>
<div class="screen" style="position:absolute;left:{pad}px;right:{pad}px;top:{h*(0.30 if h<1000 else 0.33)}px;bottom:-40px;border-radius:44px 44px 0 0;box-shadow:0 0 0 8px #0f172a,0 30px 80px rgba(18,70,154,.35);padding:22px 22px 0;font-size:{16*scale}px">
{fn()}<div class="tabs" style="font-size:{12*scale}px;bottom:40px">{tabs}</div></div>'''

def mac(w, h, slide):
    _, title, sub, tab, fn = slide
    items = "".join(f'<div style="padding:10px 14px;border-radius:8px;margin:2px 0;{"background:#cfe0ff;color:#12469a;font-weight:700" if t==tab else "color:#334155"}">{t}</div>' for t in ["Lookup", "Library", "Documents", "Settings"])
    return f'''<div class="bg"></div>
<div style="position:absolute;left:50px;top:110px;width:380px">
<div class="brand" style="font-size:16px"><img src="{LOGO}" style="width:40px;height:40px">LEXORA</div>
<h1 style="font-size:32px;margin-top:24px">{nl(title)}</h1>
<p class="sub" style="font-size:14px;margin-top:12px">{sub}</p>
<p class="sub" style="font-size:13px;margin-top:24px;color:#12469a;font-weight:700">⌘K 로 어디서든 즉시 검색</p></div>
<div style="position:absolute;left:450px;top:70px;width:790px;height:660px;border-radius:14px;background:#fff;overflow:hidden;box-shadow:0 30px 80px rgba(18,70,154,.35),0 0 0 1px #cbd5e1;display:flex;flex-direction:column">
<div style="height:40px;background:#e5e9f2;display:flex;align-items:center;gap:8px;padding-left:16px"><i style="width:13px;height:13px;border-radius:50%;background:#ff5f57"></i><i style="width:13px;height:13px;border-radius:50%;background:#febc2e"></i><i style="width:13px;height:13px;border-radius:50%;background:#28c840"></i><span style="margin-left:270px;font-size:13px;font-weight:600;color:#475569">LEXORA</span></div>
<div style="display:flex;flex:1"><div style="width:220px;background:#eef2f9;padding:16px 12px;font-size:16px">{items}</div>
<div class="screen" style="flex:1;padding:22px 30px;font-size:16px">{fn()}</div></div></div>'''

def render(html, w, h, scale, out):
    full = f"<html><head><meta charset='utf-8'><style>{CSS}</style></head><body style='width:{w}px;height:{h}px;position:relative;overflow:hidden'>{html}</body></html>"
    with tempfile.NamedTemporaryFile("w", suffix=".html", delete=False) as f:
        f.write(full)
    out.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["google-chrome", "--headless=new", "--no-sandbox", "--disable-gpu", "--hide-scrollbars",
                    f"--force-device-scale-factor={scale}", f"--window-size={w},{h}",
                    f"--screenshot={out}", "file://" + f.name], check=True, capture_output=True)
    Image.open(out).convert("RGB").save(out)

def main():
    for s in SLIDES:
        n = s[0]
        render(phone_like(430, 932, s, 1.0, 34), 430, 932, 3, OUT / "iphone" / f"{n}.png")
        render(phone_like(1032, 1376, s, 1.5, 70), 1032, 1376, 2, OUT / "ipad" / f"{n}.png")
        render(mac(1280, 800, s), 1280, 800, 2, OUT / "macos" / f"{n}.png")
    for dev, size in {"iphone": (1290, 2796), "ipad": (2064, 2752), "macos": (2560, 1600)}.items():
        for p in sorted((OUT / dev).glob("*.png")):
            im = Image.open(p)
            assert im.size == size and im.mode == "RGB", (p, im.size, im.mode)
    print("OK")

if __name__ == "__main__":
    main()
