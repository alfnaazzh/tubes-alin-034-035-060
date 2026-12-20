"""Buat HTML mandiri dari WASM dan modul web yang sama. Jalankan setelah build WASM."""
from base64 import b64encode
from pathlib import Path
import re

root = Path(__file__).resolve().parents[1]
public = root / 'public'
html = (public / 'index.html').read_text(encoding='utf-8')
html = html[:html.index('  <div id="login-box">')] + html[html.index('  <div class="topbar">'):]
html = html.replace('Belum login', 'Vector Valley').replace('Login untuk mulai bermain.', 'Memuat…')
html = html.replace('💾 Simpan ke SQLite', 'Simpan di browser')
html = html.replace('<button id="btn-save"', '<button id="restart" hidden>Main lagi</button><button id="btn-save"')
template, code = html.split('  <script type="module">')
controls = code[code.index('    let engine ='):code.index("    loginForm.addEventListener")]
loop = code[code.index("        const ctx ="):code.index("      } catch (err) {\n        loginErr.textContent")]
wasm = b64encode((public/'pkg/game_wasm_bg.wasm').read_bytes()).decode()
parts = []
for name in ('pkg/game_wasm.js','garden-art.js','vector-preview.js','garden.js'):
    source = (public/name).read_text(encoding='utf-8')
    source = re.sub(r'^(?:import |export \{).*$', '', source, flags=re.M)
    parts.append(re.sub(r'^export ', '', source, flags=re.M))
script = """
const key = 'vector-valley-garden-v1';
const hudEl = document.getElementById('hud');
const saveBtn = document.getElementById('btn-save');
const saveMsgEl = document.getElementById('save-msg');
const puzzle = document.getElementById('puzzle');
const restart = document.getElementById('restart');
document.getElementById('close-puzzle').onclick = () => puzzle.close();
let level;
""" + controls + """
function startOffline() {
    let data;
    try { data = JSON.parse(localStorage.getItem(key)); } catch {}
    data ??= {pos_x:32, pos_y:112, distance_walked:0};
    const wasmMod = {GameEngine, Garden, garden_sprites};
    const wasm = initSync({module: Uint8Array.from(atob('""" + wasm + """'), c => c.charCodeAt(0))});
    engine = new GameEngine(data.pos_x, data.pos_y);
    saveBtn.disabled = false;
""" + loop + """
}
saveBtn.onclick = () => {
    if (!engine || engine.is_spotted()) {
        saveMsgEl.textContent = 'Tunggu respawn.';
        return;
    }
    try {
        localStorage.setItem(key, JSON.stringify(level.payload()));
        saveMsgEl.textContent = 'Tersimpan.';
    } catch {
        saveMsgEl.textContent = 'Browser menolak penyimpanan.';
    }
    setTimeout(() => saveMsgEl.textContent='', 2600);
};
restart.onclick = () => {
    if (confirm('Mulai dari awal dan hapus progres di browser ini?')) {
        try { localStorage.removeItem(key); } catch {}
        location.reload();
    }
};
try { startOffline(); } catch (error) {
    hudEl.textContent = 'Game gagal dimuat. Buka di Chrome atau Edge.';
    console.error(error);
}
"""
script = script.replace('level.paint();', "level.paint();\n            restart.hidden = hudEl.textContent !== 'Level 1 Completed';")
output = template + '  <script type="module">\n' + '\n'.join(parts) + script + '</script>\n</body></html>\n'
(root/'Main-Offline.html').write_text(output,encoding='utf-8')
