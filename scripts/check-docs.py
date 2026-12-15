"""Cross-check the public guides and offline comparison with the standard library."""
from pathlib import Path
import json
import re
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs"


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def text(path):
    return path.read_text(encoding="utf-8")


def headings(path):
    names = re.findall(r"^#{1,6} (.+)$", text(path), re.M)
    return {re.sub(r"[^\w -]", "", n.lower()).replace(" ", "-") for n in names}


def check_links():
    count = 0
    for path in [ROOT / "README.md", *DOCS.glob("*.md"), *DOCS.glob("*.html")]:
        source = text(path)
        require(source.count("```") % 2 == 0, f"Unclosed block in {path}")
        links = re.findall(r"\]\(([^)\s]+)\)", source)
        links.extend(re.findall(r'(?:href|src)="([^"]+)"', source))
        for link in links:
            url = urlsplit(link)
            if url.scheme or url.netloc:
                continue
            target = (path.parent / url.path).resolve() if url.path else path
            require(target.is_relative_to(ROOT) and target.exists(), f"{path}: {link}")
            if url.fragment:
                ids = (headings(target) if target.suffix == ".md"
                       else re.findall(r'\bid="([^"]+)"', text(target)))
                require(url.fragment in ids, f"Broken anchor in {path}: {link}")
            count += 1
    print(f"PASS {count} local links and anchors")


def matrix(source, heading, names):
    lines = text(source).splitlines()
    start = lines.index("| " + heading + " | " + " | ".join(names) + " |")
    rows = []
    for line in lines[start + 2:]:
        if not line.startswith("|"):
            break
        cells = [v.strip(" *") for v in line.strip("|").split("|")]
        require(len(cells) == len(names) + 1, f"Invalid row in {source}: {line}")
        rows.append(cells)
    require(len(rows) == 11, f"Expected ten rows and totals in {source}")
    return rows


def check_comparison():
    source = text(DOCS / "compare.html")
    payload = re.search(r'<script id="rubric" type="application/json">(.*?)</script>', source, re.S)
    require(payload, "Missing offline comparison data")
    data = json.loads(payload.group(1))
    names, checks, columns = (data[k] for k in ("names", "checks", "evidence"))
    require(len(set(names)) == len(names) == len(columns) == 6, "Expected six products")
    require(len(checks) == 10 and all(len(c) == 3 for c in checks), "Expected 20 checks")
    require(all(len(c) == 10 for c in columns), "Incomplete product data")
    guide = DOCS / "comparison.md"
    detail = matrix(guide, "Category", names)
    readme = matrix(ROOT / "README.md", "Workflow", names)
    for row, check in enumerate(checks):
        require("| " + " | ".join(check) + " |" in text(guide), f"Check mismatch: {check}")
        require(detail[row][0] == check[0], f"Order mismatch at {check[0]}")
    for n, col in enumerate(columns, 1):
        total = 0
        for row, code in enumerate(col):
            require(code in ("-", "A", "B", "AB"), f"Invalid evidence: {code}")
            points = len(code.strip("-"))
            total += points
            require(detail[row][n] == code.replace("-", "—"), f"Evidence mismatch: {n}/{row}")
            require(readme[row][n] == (str(points) if points else "—"), f"Score mismatch: {n}/{row}")
        require(detail[-1][n] == readme[-1][n] == str(total), f"Total mismatch: {names[n-1]}")
    print("PASS 120 evidence cells and six totals across all three views")

    current = re.search(r'<script id="desktop" type="application/json">(.*?)</script>', source, re.S)
    require(current, "Missing desktop evidence")
    desktop = json.loads(current.group(1))
    products = desktop["names"]
    require(len(products) == 6 and products[1:] == names[1:], "Desktop product mismatch")
    require(len(desktop["evidence"]) == len(products), "Missing desktop column")
    table = matrix(DOCS / "competition.md", "Category", products)
    summary = text(ROOT / "README.md").split("| Desktop workspace |", 1)[1].split("\n\n", 1)[0]
    scores = {}
    for line in summary.splitlines()[2:]:
        product, score, _ = [s.strip(" *") for s in line.split("|")[1:-1]]
        require(product not in scores, f"Repeated score for {product}")
        scores[product] = score
    for n, col in enumerate(desktop["evidence"], 1):
        require(len(col) == 10 and col[-1] in ("-", "A"), "Desktop excludes mobile")
        for row, code in enumerate(col):
            require(code in ("-", "A", "B", "AB"), f"Invalid evidence: {code}")
            require(table[row][0] == checks[row][0], f"Desktop order mismatch at {row}")
            require(table[row][n] == code.replace("-", "—"), f"Desktop mismatch: {n}/{row}")
        total = sum(len(code.strip("-")) for code in col)
        product = products[n - 1]
        require(table[-1][n] == str(total) and scores[product] == f"{total} / 19",
                f"Desktop total mismatch for {product}")
    print("PASS 114 desktop checks and six totals across all three views")


if __name__ == "__main__":
    check_links()
    check_comparison()
