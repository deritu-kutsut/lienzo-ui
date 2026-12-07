import re

es = open('assets/i18n/es.tsv', encoding='utf-8').read()
keys = set(l.split('\t')[0] for l in es.splitlines() if '\t' in l and not l.startswith('#'))
pat = re.compile(r'\bt(?:f)?\(\s*"([^"]*)"')
files = ['src/mcicons.rs', 'src/mchtml.rs', 'src/mcpages.rs', 'src/mcpieces.rs', 'src/mctry.rs', 'src/mcprofile.rs', 'src/components_ui.rs', 'src/components.rs', 'src/canvas.rs', 'src/panels.rs', 'src/app.rs', 'src/main.rs', 'src/review.rs']
miss = set()
for f in files:
    s = open(f, encoding='utf-8').read()
    for m in pat.finditer(s):
        k = m.group(1)
        if k and k not in keys:
            miss.add((f.split('/')[-1], k))
for f, k in sorted(miss):
    print(f, '|', k[:100])
print(len(miss), 'missing')
