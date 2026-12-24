# SPDX-License-Identifier: MIT OR Apache-2.0
"""Times ordy beside import-linter, grimp and Tach on public projects.

    python3 tools/compare/compare.py <folder> [--rounds 11]

Everything it makes stands in <folder>: one environment for each tool, the
projects at their commits, the contracts it draws, and `results/`. Beside
this file, `cases.toml` is what it runs, and `<tool>.lock` what it installs.

In a round each tool runs in turn on a first run, its cache emptied; then
each with nothing changed; then each after one import is added. Who goes first
moves on by one each round. A case whose answers differ has no times.
"""

import argparse
import json
import os
import platform
import re
import shutil
import statistics
import subprocess
import sys
import time
import tomllib
from pathlib import Path

TABLE = tomllib.loads(Path(__file__).with_name("cases.toml").read_text())
STATES = ("first run", "nothing changed", "one import added")

GRAPH = """
import sys, {module} as grimp
graph = grimp.build_graph({package!r}, cache_dir={cache!r})
print("modules", len(graph.modules), "imports", graph.count_imports())
if sys.argv[1:]:
    for one in graph.modules:
        for other in graph.find_modules_directly_imported_by(one):
            print(one, "->", other)
"""
QUESTION = """
import {module} as grimp
graph = grimp.build_graph({package!r}, cache_dir={cache!r})
print("imports in the chain:", len(graph.find_shortest_chain({start!r}, {end!r})) - 1)
"""


class Bench:
    """The folder that a comparison works in, and how a tool is run there."""

    def __init__(self, folder: Path) -> None:
        self.folder = folder
        self.out = folder / "results"
        self.out.mkdir(parents=True, exist_ok=True)
        (folder / "home").mkdir(exist_ok=True)

    def prepare(self) -> None:
        """Installs each tool in its own environment, from its lock alone, and fetches each project."""
        for tool in TABLE["tools"]:
            place, lock = self.folder / "envs" / tool, Path(__file__).with_name(f"{tool}.lock")
            if not place.exists():
                quiet(sys.executable, "-m", "venv", place)
                quiet(place / "bin/pip", "install", "--quiet", "--require-hashes", "--no-deps", "--only-binary", ":all:", "-r", lock)
        for name, project in TABLE["projects"].items():
            tree = self.tree(name)
            if not tree.exists():
                quiet("git", "init", "--quiet", tree)
                quiet("git", "-C", tree, "fetch", "--quiet", "--depth", "1", project["address"], project["commit"])
                quiet("git", "-C", tree, "checkout", "--quiet", "--detach", project["commit"])

    def tree(self, project: str) -> Path:
        """Returns the project's checkout."""
        return self.folder / "projects" / project

    def cache(self, runner: str) -> Path:
        """Returns the folder that a runner keeps its cache in."""
        return self.folder / "cache" / runner.replace(" ", "-")

    def empty(self, runner: str) -> None:
        """Empties a runner's cache."""
        shutil.rmtree(self.cache(runner), ignore_errors=True)
        self.cache(runner).mkdir(parents=True)

    def run(self, runner: str, command: list[str], project: str) -> tuple[float, float, float, str]:
        """Runs one command; returns its wall and processor seconds, its peak in MiB, and its output."""
        tree = self.tree(project)
        env = {
            "PATH": f"{self.folder / 'envs' / command[0] / 'bin'}:/usr/bin:/bin",
            "HOME": str(self.folder / "home"),
            "COLUMNS": "1000",
            "ORDY_CACHE_DIR": str(self.cache(runner)),
        }
        if command[0] == "import-linter":
            env["PYTHONPATH"] = str(tree / TABLE["projects"][project].get("root", "."))
        written = self.folder / "output.txt"
        with written.open("wb") as output:
            start = time.perf_counter()
            child = subprocess.Popen(command[1:], cwd=tree, env=env, stdout=output, stderr=subprocess.STDOUT)
            _, status, used = os.wait4(child.pid, 0)
            wall = time.perf_counter() - start
        child.returncode = os.waitstatus_to_exitcode(status)
        # Linux counts the peak in KiB, and macOS in bytes.
        peak = used.ru_maxrss / (1024 * 1024 if sys.platform == "darwin" else 1024)
        return wall, used.ru_utime + used.ru_stime, peak, written.read_text()


def quiet(*command: object) -> None:
    """Runs a command that must succeed."""
    subprocess.run([str(part) for part in command], check=True)


def draw(tree: Path, package: str, first: int | None, *, direct: bool) -> None:
    """Writes the drawn contracts, `compare.ini`, and for straight imports Tach's `tach.toml`."""
    folders = sorted(path.parent.name for path in (tree / package).glob("*/__init__.py"))
    lines = ["[importlinter]", f"root_package = {package}"]
    for name in folders[:first]:
        lines += ["", f"[importlinter:contract:{name}]", f"name = {name} imports no other", "type = forbidden"]
        lines += [f"source_modules = {package}.{name}", "forbidden_modules ="]
        lines += [f"    {package}.{other}" for other in folders if other != name]
        lines += ["allow_indirect_imports = True"] if direct else []
    (tree / "compare.ini").write_text("\n".join(lines) + "\n")
    if direct:
        beside = sorted(path.name for path in tree.iterdir() if path.is_dir() and path.name != package)
        lines = ['source_roots = ["."]', f"exclude = {json.dumps([f'{name}/**' for name in beside])}"]
        lines += ["ignore_type_checking_imports = false"]
        for name in folders:
            lines += ["", "[[modules]]", f'path = "{package}.{name}"', "depends_on = []"]
        (tree / "tach.toml").write_text("\n".join(lines) + "\n")


def commands(bench: Bench, case: dict) -> dict[str, list[str]]:
    """Returns each runner's command: its environment's name, then the words."""
    kind, package = case["kind"], TABLE["projects"][case["project"]].get("package")
    if kind in ("graph", "question"):
        found = {}
        for runner, tool, module in (("grimp", "import-linter", "grimp"), ("ordy in Python", "ordy", "ordy.grimp")):
            words = {"module": module, "package": package, "cache": str(bench.cache(runner))}
            text = GRAPH if kind == "graph" else QUESTION
            text = text.format(**words, start=case.get("from"), end=case.get("to"))
            found[runner] = [tool, "python", "-c", text]
        if kind == "question":
            start, end = (f"{case[side].replace('.', '/')}/__init__.py" for side in ("from", "to"))
            found["ordy"] = ["ordy", "ordy", "why", start, "--to", end]
        return found
    drawn = kind != "own"
    if drawn:
        draw(bench.tree(case["project"]), package, case.get("first"), direct=kind == "direct")
    linter = ["import-linter", "lint-imports", *(["compare.ini"] if drawn else []), "--no-logo"]
    found = {
        "import-linter": [*linter, "--cache-dir", str(bench.cache("import-linter"))],
        "ordy": ["ordy", "ordy", "check", "--compat", "--human", *(["--config", "compare.ini"] if drawn else [])],
    }
    if kind == "direct":
        found["tach"] = ["tach", "tach", "check"]
    return found


def answer(case: dict, tree: Path, text: str) -> frozenset:
    """Reads what a run answered, in one form for every tool.

    Contracts: each contract's verdict, and each pair of packages that breaks
    one. Straight imports: each file with the package that it may not import.
    """
    if case["kind"] == "graph":
        return frozenset(text.splitlines())
    if case["kind"] == "question":
        if text.startswith("{"):
            return frozenset({f"imports in the chain: {len(json.loads(text)['result']['witness']['hops'])}"})
        return frozenset(text.splitlines())
    pairs = re.findall(r"^(\S+) is not allowed to import (\S+):$", text, re.M)
    if case["kind"] != "direct":
        return frozenset(re.findall(r"^(.+?) (KEPT|BROKEN|NOT JUDGED)\b", text, re.M)) | frozenset(pairs)
    found = set(re.findall(r"^\[FAIL\] (\S+?):\d+: .* cannot depend on '(\S+)'\.$", text, re.M))
    target = None
    for line in text.splitlines():
        if pair := re.match(r"\S+ is not allowed to import (\S+):$", line):
            target = pair[1]
        elif target and (hop := re.match(r"[ -]*(\S+) -> \S+", line)):
            path = hop[1].replace(".", "/")
            found.add((f"{path}/__init__.py" if (tree / path).is_dir() else f"{path}.py", target))
    return frozenset(found)


def differences(answers: dict[str, frozenset]) -> list[str]:
    """Returns what the runners' answers do not share, and each that answered nothing."""
    shared = frozenset.intersection(*answers.values())
    found = [f"{runner} gave no answer" for runner, given in answers.items() if not given]
    for runner, given in answers.items():
        if alone := sorted(map(str, given - shared)):
            found.append(f"{runner} alone, {len(alone)}: {'; '.join(alone[:5])}")
    return found


def compare(bench: Bench, case: dict, rounds: int, raw: list[str]) -> list[str]:
    """Runs a case; returns its lines of the table, or its differences."""
    project = TABLE["projects"][case["project"]]
    tree, edited = bench.tree(case["project"]), bench.tree(case["project"]) / project["file"]
    before = edited.read_bytes()
    runners, times = commands(bench, case), {}
    for turn in range(rounds + 1):
        order = list(runners)[turn % len(runners) :] + list(runners)[: turn % len(runners)]
        for state in STATES:
            if state == "one import added":
                edited.write_bytes(before + f"\nimport {project['import']}\n".encode())
            answers = {}
            try:
                for runner in order:
                    if state == "first run":
                        bench.empty(runner)
                    # The round before the first is not timed: it reads the files
                    # into memory for every tool, and lists the whole graph.
                    whole = ["all"] if turn == 0 and case["kind"] == "graph" else []
                    wall, processor, peak, text = bench.run(runner, runners[runner] + whole, case["project"])
                    answers[runner] = answer(case, tree, text)
                    if turn:
                        times.setdefault((state, runner), []).append((wall, processor, peak))
            finally:
                edited.write_bytes(before)
            if found := differences(answers):
                return [f"| {case['name']} | {state} | answers differ, not timed | {' / '.join(found)} | | |"]
            if turn == 0:
                print(f"{case['name']}, {state}: the same answer, {len(answers[order[0]])} parts", flush=True)
    lines = []
    for state, runner in ((state, runner) for state in STATES for runner in runners):
        taken = times[state, runner]
        for turn, (wall, processor, peak) in enumerate(taken, 1):
            raw.append(f"{case['name']}\t{state}\t{turn}\t{runner}\t{wall:.4f}\t{processor:.4f}\t{peak:.1f}")
        wall, processor, peak = (sorted(column) for column in zip(*taken, strict=True))
        spread = f"{statistics.median(wall):.3f} s ({wall[0]:.3f} to {wall[-1]:.3f})"
        used = f"{statistics.median(processor):.3f} s | {statistics.median(peak):.0f} MiB"
        lines.append(f"| {case['name']} | {state} | {runner} | {spread} | {used} |")
    return lines


def prove(bench: Bench) -> None:
    """Plants a difference and a stale cache in kedro, and stops unless both are caught."""
    case = {"name": "the proof", "project": "kedro", "kind": "own"}
    tree, runners = bench.tree("kedro"), commands(bench, case)
    file = tree / "kedro/config/abstract_config.py"
    before, old = file.read_bytes(), time.time() - 3600
    kept, broken = before + b"\n#mport kedro.runner\n", before + b"\nimport kedro.runner\n"

    def ask(runner: str, text: bytes) -> frozenset:
        file.write_bytes(text)
        os.utime(file, (old, old))
        return answer(case, tree, bench.run(runner, runners[runner], "kedro")[3])

    try:
        for runner in runners:
            bench.empty(runner)
        right = {runner: ask(runner, kept) for runner in runners}
        planted = differences({"import-linter": right["import-linter"], "ordy": ask("ordy", broken)})
        print("a planted difference:", planted or "NOT CAUGHT")
        # Emptying a folder is a first run only where the tool keeps its cache there.
        held = {runner: any(bench.cache(runner).iterdir()) for runner in runners}
        print("each cache is in the folder that a first run empties:", held)
        # The file changes and keeps its size and its time, as no editor leaves it.
        for runner in runners:
            bench.empty(runner)
            ask(runner, kept)
        stale = {runner: ask(runner, broken) == right[runner] for runner in runners}
        print("a planted stale cache gives the old answer:", stale)
        for runner in runners:
            bench.empty(runner)
        first = {runner: ask(runner, broken) for runner in runners}
        cleared = not differences(first) and first["ordy"] != right["ordy"]
        print("a first run gives the new answer:", cleared)
    finally:
        file.write_bytes(before)
    if not (planted and all(held.values()) and any(stale.values()) and cleared):
        sys.exit("the proof failed: no time is worth reading")


def machine(bench: Bench) -> str:
    """Returns what the machine is, and every version that runs; stops where one is not the stated one."""
    info = Path("/proc/cpuinfo")
    model = re.findall(r"model name\s*: (.*)", info.read_text())[:1] if info.exists() else [platform.processor()]
    lines = [f"{platform.platform()}, {model[0] if model else ''}, {os.cpu_count()} processors", f"Python {platform.python_version()}"]
    for tool, stated in TABLE["tools"].items():
        pip = bench.folder / "envs" / tool / "bin/pip"
        frozen = subprocess.run([pip, "freeze"], check=True, capture_output=True, text=True).stdout.split()
        if missing := sorted(set(stated) - set(frozen)):
            sys.exit(f"{tool}'s environment lacks what cases.toml states: {', '.join(missing)}")
        lines.append(f"{tool}: {', '.join(frozen)}")
    floor = bench.run("nothing", ["ordy", "true"], "kedro")[2]
    return "\n".join([*lines, f"no peak below {floor:.0f} MiB can be read: a program that does nothing shows it"])


def main() -> None:
    """Prepares the folder, proves the comparison, runs every case, and writes the results after each."""
    asked = argparse.ArgumentParser(description="Times ordy beside import-linter, grimp and Tach.")
    asked.add_argument("folder", type=Path)
    asked.add_argument("--rounds", type=int, default=11)
    given = asked.parse_args()
    bench = Bench(given.folder.resolve())
    bench.prepare()
    about = machine(bench)
    print(about, flush=True)
    prove(bench)
    raw = ["case\tstate\tround\ttool\twall\tprocessor\tpeak"]
    table = ["| Case | State | Tool | Median of the wall time (range) | Processor | Peak |", "|---|---|---|---|---|---|"]
    for case in TABLE["cases"]:
        table += compare(bench, case, given.rounds, raw)
        (bench.out / "raw.tsv").write_text("\n".join(raw) + "\n")
        (bench.out / "table.md").write_text("\n".join([about.replace("\n", "\n\n"), "", *table]) + "\n")
    print("\n".join(table))
    if any("answers differ" in line for line in table):
        sys.exit(1)


if __name__ == "__main__":
    main()
