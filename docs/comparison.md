# ordy beside import-linter, grimp and Tach

For a team that is choosing a tool to hold its imports to rules, or that uses one of these already: what each tool can do, and how long each takes on public projects. We make ordy, so the page says where each statement comes from, and shows where ordy is behind as plainly as where it is ahead.

Everything here was tried with ordy 0.1.0, import-linter 2.18 on grimp 3.21, and Tach 0.35.3, on the 24th of December 2026. import-linter builds its graph with grimp; each has a column, because teams also use grimp by itself. If we have your tool wrong, or your own run says otherwise, please [open an issue](https://github.com/multistable/ordy/issues): [one command](#4-run-it-yourself) runs every case again.

## 1. What each tool can do

"Tried" marks a cell that rests on a run of that version, where we found no sentence in the tool's own pages. "Not found" means that we looked and found neither. [Section 5](#5-where-each-row-comes-from) gives the source of each row.

| | ordy | import-linter | grimp | Tach |
|---|---|---|---|---|
| **Kinds of rule** | forbidden imports, layers, folders that say what they import and offer, cycles; none that you write in code | forbidden, protected and private modules, layers, independence, cycles between siblings; and types that you write yourself in Python | a query for layers, and one for the imports to remove to end a package's cycles; the rest is your own code | allowed and forbidden modules, layers, interfaces, cycles among the dependencies that you declare (a flag, off by default); a type of your own not found |
| **A rule follows imports through other files** | yes | yes | yes, by a query | no, it judges straight imports (tried) |
| **Breaches that the code already has don't fail the check** | yes, against a commit | you list the imports to ignore | not found | `tach sync` writes today's imports down as allowed; or you mark an import as ignored, or a module as unchecked |
| **What others may import of a part** | by file | by module, and by who imports it; modules whose names begin with an underscore can be kept to their own package | not found | by module, by the names inside it, and by who imports it |
| **Questions from the command line** | the route between two files, with lines; what a file loads; what loads it | a graph of what a package's children import of each other, as DOT or in your browser, with how many imports are behind each arrow, and which arrows to remove to end its cycles | no command (tried) | the files that a file loads, or that load it, with no route (tried); a module's imports, its uses and its outside packages, with lines |
| **Answers inside a running Python process** | yes, on a graph that never changes | in a contract type that you write, which is given grimp's graph | yes, on a graph that you can change | no page describes one; its compiled module `tach.extension`, which its commands call, gives a file's imports with their lines, the files that a file loads or that load it, and what `tach check` finds (tried) |
| **A picture of the graph** | no (tried) | a DOT file, and a page in your browser | no (tried); its pages show how to hand the graph to NetworkX | a DOT file, Mermaid, and a page on the web |
| **The tests that a change owes** | yes, each with the reason; to skip the others it needs a recording of a full run | not found | not found | yes, and a plugin for pytest that skips the others |
| **Imports against the packages you declare** | no (tried) | not found | not found | yes |
| **Setting it up** | `ordy init` writes a first file and asks nothing; a commit hook that you copy from our pages | you write the file; it has a hook for pre-commit | nothing to set up | a guided set-up in the terminal, an extension for VS Code, and a commit hook that it installs |

Two more differences:

- **Where it runs.** ordy judges a git repository, from its top, and refuses a folder in none. The other three need no repository to judge or to answer.
- **A module named in a string,** as in `importlib.import_module("shop.store")`: ordy reports it as an import that may happen. grimp does not see it (tried). Tach's pages say that it does not support it, but it has a setting that they do not describe, `include_string_imports`, which finds a name with two dots or more (tried).

ordy runs no contract type that you write, draws no picture of your architecture, and gives no graph that you can change in Python. import-linter does the first, import-linter and Tach the second, and grimp the third; and import-linter hands grimp's graph to a contract type that you write. If you want your third-party imports held to the packages you declare, or a public interface held name by name, Tach does that and ordy does not.

## 2. What is timed

Every case, project and state below was fixed before the first run on the machines whose figures are shown, and none was changed or dropped for its result. Each has a first run, with the tool's cache empty; a run with nothing changed; and a run after one import is added to one file.

| Case | Tools | Why it is here |
|---|---|---|
| usethis, its own 12 contracts | import-linter, ordy | a small project, whose contracts ordy's own tests also judge |
| wemake-python-styleguide, its own 6 | import-linter, ordy | the same |
| kedro, its own 4 | import-linter, ordy | the same |
| opensre, its own 4 | import-linter, ordy | the largest project we found with over 10,000 stars and contracts of built-in types that both tools judge: about 2,500 modules |
| Django, 16 drawn | import-linter, ordy | a large project, with contracts that we drew |
| home-assistant, 7 drawn | import-linter, ordy | a very large one |
| home-assistant, the first 2 of them | import-linter, ordy | few contracts on a very large project, where ordy was slowest beside import-linter when we first measured |
| home-assistant, 7 drawn, straight imports alone | import-linter, ordy, Tach | a rule that all three can state |
| home-assistant, the graph | grimp, ordy | the same short Python script for both, with only its import changed |
| home-assistant, the shortest chain between two modules | grimp, ordy | the same script again, and `ordy why`, each in a new process |

**The contracts that we drew follow one rule:** each package directly inside the project's package may import none of the others, one `forbidden` contract for each, in the order of their names. The projects did not ask for these contracts. All 16 of Django's are broken, and 5 of home-assistant's 7, so a run also finds the chains and prints them. The projects' own contracts are all kept.

**Tach runs with two settings that are not its defaults,** so that all three judge the same imports. The first is [`ignore_type_checking_imports`](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/configuration.md): by default Tach lets an import under `if TYPE_CHECKING:` pass, and import-linter and ordy judge such an import here, so the script sets it to false. The second is `exclude`, which the script sets to the folders beside the package, since import-linter does not read them either. Our list replaces [Tach's default one](https://github.com/tach-org/tach/blob/v0.35.3/src/config/project.rs), of `tests`, `docs`, `venv` and two kinds of folder that tools write. That changes nothing that Tach reads here: inside the package only one folder has such a name, and it holds two pictures.

**A time counts only where the answers agree.** The script reads the answer of every run: each contract's verdict, and each pair of packages that breaks one; for straight imports, each file with each package that it may not import; for the graph, every import; and for a chain its length, since two chains of one length can both be the shortest. A case whose answers differ is named and gets no time.

**What is not timed, and why:**

- Tach, on every case but one. Its rules judge straight imports, and the other contracts follow chains, so it would answer another question.
- kopf, whose contracts ordy's tests also judge. One of them is of a type that the project wrote itself, which import-linter runs and ordy never does.

## 3. The figures

The job ran twice on the 24th of December 2026, on two of GitHub's hosted Linux machines, `ubuntu-24.04`, each with 4 processors: [one with an Intel Xeon 6975P-C](https://github.com/multistable/ordy/actions/runs/51611607299), and [one with an AMD EPYC 9V74](https://github.com/multistable/ordy/actions/runs/51616415824). In a job all the tools run on the one machine. They take turns through eleven rounds, and the first place moves on by one each round. Every answer agreed in both jobs, so no case fell out.

### Side by side

Each time is the median of the eleven, in seconds: on the Intel machine, then on the AMD one. The memory is the peak, in MiB. In each column, the least of each case is in bold.

| Case | Tool | First run | Nothing changed | One import added | Memory, first run |
|---|---|---|---|---|---|
| usethis, its own 12 contracts | import-linter | 0.125 / 0.143 | 0.124 / 0.139 | 0.124 / 0.139 | 31 / 31 |
|  | ordy | **0.035 / 0.039** | **0.011 / 0.012** | **0.021 / 0.024** | **22 / 22** |
| wemake-python-styleguide, its own 6 | import-linter | 0.121 / 0.137 | 0.117 / 0.135 | 0.117 / 0.135 | 32 / 32 |
|  | ordy | **0.021 / 0.024** | **0.009 / 0.011** | **0.016 / 0.019** | **18 / 18** |
| kedro, its own 4 | import-linter | 0.115 / 0.131 | 0.110 / 0.126 | 0.111 / 0.127 | 32 / 32 |
|  | ordy | **0.022 / 0.024** | **0.009 / 0.010** | **0.014 / 0.016** | **19 / 19** |
| opensre, its own 4 | import-linter | **0.300 / 0.353** | 0.231 / 0.282 | 0.232 / 0.282 | **53 / 53** |
|  | ordy | 0.394 / 0.444 | **0.060 / 0.068** | **0.197 / 0.234** | 75 / 75 |
| Django, 16 drawn | import-linter | 1.506 / 1.468 | 1.475 / 1.442 | 1.474 / 1.456 | **42 / 42** |
|  | ordy | **0.416 / 0.447** | **0.303 / 0.317** | **0.344 / 0.368** | 76 / 76 |
| home-assistant, 7 drawn | import-linter | 19.768 / 17.802 | 19.575 / 17.654 | 19.573 / 17.646 | **151 / 151** |
|  | ordy | **7.612 / 8.596** | **6.400 / 7.239** | **7.020 / 7.950** | 1,488 / 1,490 |
| home-assistant, the first 2 of them | import-linter | **1.233 / 1.456** | 0.950 / 1.169 | **0.953 / 1.167** | **151 / 151** |
|  | ordy | 1.602 / 1.863 | **0.337 / 0.436** | 0.995 / 1.283 | 285 / 279 |
| home-assistant, 7 drawn, straight imports alone | import-linter | 3.860 / 4.024 | 3.582 / 3.729 | 3.540 / 3.740 | 151 / 151 |
|  | ordy | 1.668 / 1.915 | **0.381 / 0.474** | 1.054 / 1.322 | 280 / 279 |
|  | Tach | **0.902 / 1.143** | 0.900 / 1.144 | **0.901 / 1.156** | **107 / 111** |
| home-assistant, the graph | grimp | **1.100 / 1.264** | 0.816 / 0.993 | **0.805 / 0.981** | **143 / 143** |
|  | ordy in Python | 3.089 / 3.573 | **0.526 / 0.660** | 1.720 / 2.206 | 462 / 470 |
| home-assistant, the shortest chain between two modules | grimp | **1.093 / 1.266** | 0.805 / 0.987 | **0.806 / 0.977** | **143 / 143** |
|  | ordy in Python | 3.075 / 3.578 | 0.523 / 0.692 | 1.728 / 2.246 | 473 / 462 |
|  | ordy | 2.809 / 3.201 | **0.248 / 0.312** | 1.412 / 1.803 | 460 / 462 |

"ordy in Python" is `ordy.grimp`, which answers under grimp's own names; "ordy" in the last case is `ordy why`.

### Where ordy is behind

**In time,** another tool was faster in these, on both machines:

| Case | State | The faster tool | ordy |
|---|---|---|---|
| opensre, its own 4 | first run | import-linter, 0.300 / 0.353 | 0.394 / 0.444 |
| home-assistant, the first 2 of them | first run | import-linter, 1.233 / 1.456 | 1.602 / 1.863 |
| home-assistant, the first 2 of them | one import added | import-linter, 0.953 / 1.167 | 0.995 / 1.283 |
| home-assistant, 7 drawn, straight imports alone | first run | Tach, 0.902 / 1.143 | 1.668 / 1.915 |
| home-assistant, 7 drawn, straight imports alone | one import added | Tach, 0.901 / 1.156 | 1.054 / 1.322 |
| home-assistant, the graph | first run | grimp, 1.100 / 1.264 | 3.089 / 3.573 |
| home-assistant, the graph | one import added | grimp, 0.805 / 0.981 | 1.720 / 2.206 |
| home-assistant, the shortest chain between two modules | first run | grimp, 1.093 / 1.266 | 3.075 / 3.578 in Python; 2.809 / 3.201 by `ordy why` |
| home-assistant, the shortest chain between two modules | one import added | grimp, 0.806 / 0.977 | 1.728 / 2.246 in Python; 1.412 / 1.803 by `ordy why` |

**In memory,** the gap is wider. On home-assistant's seven contracts ordy takes 1,488 MiB at its peak, and import-linter 151; on the AMD machine, 1,490 and 151. ordy takes more than every other tool in each state of those seven and of Django's contracts, and on opensre and in the other home-assistant cases it takes more on a first run and after an import is added. It takes less on the three small projects, and in the remaining cases with nothing changed.

**In processor time,** which counts the work of every thread, ordy is behind in each row of the table above but one, Tach's after an import is added; and it is behind on opensre after an import is added too, with 0.277 s against import-linter's 0.237 s.

### What to know when you read them

- **The two machines differ, and the order of the tools doesn't.** On the AMD machine ordy took from 5% more time to 32% more, import-linter from 10% less to 23% more, grimp from 15% more to 23% more, and Tach from 27% more to 28% more. The fastest tool of each case and state is the same on both. How far ahead it is moves: on home-assistant's seven contracts, on a first run, import-linter took 2.6 times as long as ordy on the Intel machine, and 2.1 times on the AMD one.
- **ordy reads more, and part of its first run goes there.** For the graph and the chain, ordy reads every Python file of the repository, tests too, and grimp the package that it is given. On contracts, ordy reads [each folder that bears a package's name, wherever it stands](spec/compat.md), and import-linter and Tach the packages alone: on opensre that is 926 files of tests beside the packages' 2,503. We took those other files away and measured first runs again, in processor time, on a Mac with an Apple M5 Max and 18 processors that was running other work. On opensre without its tests, ordy took 0.75 s in place of 1.07 s, and import-linter 0.67 s. For the graph, with home-assistant's package alone in its repository, ordy took 3.3 s in place of 6.8 s, and grimp 2.4 s. So, in processor time, those files are a part of the distance, and not all of it.
- **On home-assistant's seven contracts, one takes most of import-linter's time.** It is the one that starts from `components`, which holds 10,861 of the package's 11,093 modules. By import-linter's own `--show-timings`, on the same Mac with nothing changed, that contract took 99% of the time spent on the seven contracts, in each of five runs, and 73% of the whole run, the median of the five, from 59% to 83%. ordy's time goes there too: with nothing changed, 3.8 s of processor time on that contract alone, and 3.9 s on all seven. So that case shows one very broad contract more than it shows seven, and "the first 2 of them" beside it is the case without it.
- **import-linter prints a little more.** Its report gives the line of each import in a chain, and the report that ordy writes under `--compat` does not. The script compares only what both state.
- **`tach check` keeps no cache** (tried), so its three states do the same work.
- **A first run finds the files in memory already.** One round that is not timed goes before the eleven, so each tool has read the files once before its first timed run.
- **No peak under 16 MiB can be read,** because a program that does nothing shows that much. Where ordy's peak is 16, it is 16 or less.
- **These are two large projects, four with contracts of their own, and two machines.** Your project is the case that matters to you, and the tools are quick to try on it.

### The Intel machine, whole

As the script printed it: beside each median, the lowest and the highest of the eleven; then the median processor time and the median peak memory.

Linux-7.0.0-1018-aws-x86_64-with-glibc2.39, Intel(R) Xeon(R) 6975P-C, 4 processors

Python 3.12.3

import-linter: click==8.5.1, grimp==3.21, import-linter==2.18, markdown-it-py==4.4.0, mdurl==0.1.2, Pygments==2.21.0, rich==15.0.0

ordy: ordy==0.1.0, ordy-api==0.1.0

tach: gitdb==4.0.12, GitPython==3.2.1, markdown-it-py==4.4.0, mdurl==0.1.2, networkx==3.7, prompt_toolkit==3.0.53, pydot==4.0.1, Pygments==2.21.0, pyparsing==3.3.4, PyYAML==6.0.5, rich==15.0.0, smmap==5.0.3, tach==0.35.3, tomli_w==1.2.0, wcwidth==0.9.6

no peak below 16 MiB can be read: a program that does nothing shows it

| Case | State | Tool | Median of the wall time (range) | Processor | Peak |
|---|---|---|---|---|---|
| usethis, its own 12 contracts | first run | import-linter | 0.125 s (0.125 to 0.127) | 0.144 s | 31 MiB |
| usethis, its own 12 contracts | first run | ordy | 0.035 s (0.034 to 0.036) | 0.083 s | 22 MiB |
| usethis, its own 12 contracts | nothing changed | import-linter | 0.124 s (0.121 to 0.129) | 0.134 s | 30 MiB |
| usethis, its own 12 contracts | nothing changed | ordy | 0.011 s (0.010 to 0.011) | 0.013 s | 16 MiB |
| usethis, its own 12 contracts | one import added | import-linter | 0.124 s (0.122 to 0.126) | 0.135 s | 30 MiB |
| usethis, its own 12 contracts | one import added | ordy | 0.021 s (0.021 to 0.022) | 0.032 s | 19 MiB |
| wemake-python-styleguide, its own 6 | first run | import-linter | 0.121 s (0.119 to 0.123) | 0.131 s | 32 MiB |
| wemake-python-styleguide, its own 6 | first run | ordy | 0.021 s (0.020 to 0.022) | 0.041 s | 18 MiB |
| wemake-python-styleguide, its own 6 | nothing changed | import-linter | 0.117 s (0.116 to 0.123) | 0.118 s | 31 MiB |
| wemake-python-styleguide, its own 6 | nothing changed | ordy | 0.009 s (0.009 to 0.009) | 0.010 s | 16 MiB |
| wemake-python-styleguide, its own 6 | one import added | import-linter | 0.117 s (0.116 to 0.122) | 0.119 s | 31 MiB |
| wemake-python-styleguide, its own 6 | one import added | ordy | 0.016 s (0.016 to 0.020) | 0.021 s | 18 MiB |
| kedro, its own 4 | first run | import-linter | 0.115 s (0.113 to 0.116) | 0.126 s | 32 MiB |
| kedro, its own 4 | first run | ordy | 0.022 s (0.021 to 0.022) | 0.047 s | 19 MiB |
| kedro, its own 4 | nothing changed | import-linter | 0.110 s (0.108 to 0.116) | 0.111 s | 30 MiB |
| kedro, its own 4 | nothing changed | ordy | 0.009 s (0.008 to 0.009) | 0.009 s | 16 MiB |
| kedro, its own 4 | one import added | import-linter | 0.111 s (0.110 to 0.112) | 0.111 s | 30 MiB |
| kedro, its own 4 | one import added | ordy | 0.014 s (0.014 to 0.015) | 0.018 s | 17 MiB |
| opensre, its own 4 | first run | import-linter | 0.300 s (0.297 to 0.344) | 0.521 s | 53 MiB |
| opensre, its own 4 | first run | ordy | 0.394 s (0.389 to 0.397) | 1.052 s | 75 MiB |
| opensre, its own 4 | nothing changed | import-linter | 0.231 s (0.229 to 0.239) | 0.235 s | 48 MiB |
| opensre, its own 4 | nothing changed | ordy | 0.060 s (0.059 to 0.060) | 0.063 s | 25 MiB |
| opensre, its own 4 | one import added | import-linter | 0.232 s (0.229 to 0.236) | 0.237 s | 48 MiB |
| opensre, its own 4 | one import added | ordy | 0.197 s (0.193 to 0.237) | 0.277 s | 70 MiB |
| Django, 16 drawn | first run | import-linter | 1.506 s (1.495 to 1.517) | 1.598 s | 42 MiB |
| Django, 16 drawn | first run | ordy | 0.416 s (0.402 to 0.423) | 0.688 s | 76 MiB |
| Django, 16 drawn | nothing changed | import-linter | 1.475 s (1.461 to 1.489) | 1.476 s | 36 MiB |
| Django, 16 drawn | nothing changed | ordy | 0.303 s (0.291 to 0.304) | 0.366 s | 62 MiB |
| Django, 16 drawn | one import added | import-linter | 1.474 s (1.462 to 1.488) | 1.474 s | 36 MiB |
| Django, 16 drawn | one import added | ordy | 0.344 s (0.331 to 0.346) | 0.430 s | 71 MiB |
| home-assistant, 7 drawn | first run | import-linter | 19.768 s (19.101 to 20.964) | 20.863 s | 151 MiB |
| home-assistant, 7 drawn | first run | ordy | 7.612 s (7.505 to 7.680) | 9.703 s | 1488 MiB |
| home-assistant, 7 drawn | nothing changed | import-linter | 19.575 s (18.992 to 20.222) | 19.667 s | 131 MiB |
| home-assistant, 7 drawn | nothing changed | ordy | 6.400 s (6.319 to 6.485) | 6.433 s | 1353 MiB |
| home-assistant, 7 drawn | one import added | import-linter | 19.573 s (18.934 to 20.507) | 19.668 s | 131 MiB |
| home-assistant, 7 drawn | one import added | ordy | 7.020 s (6.900 to 7.063) | 7.390 s | 1463 MiB |
| home-assistant, the first 2 of them | first run | import-linter | 1.233 s (1.207 to 1.279) | 2.227 s | 151 MiB |
| home-assistant, the first 2 of them | first run | ordy | 1.602 s (1.582 to 1.619) | 3.663 s | 285 MiB |
| home-assistant, the first 2 of them | nothing changed | import-linter | 0.950 s (0.935 to 0.964) | 0.951 s | 131 MiB |
| home-assistant, the first 2 of them | nothing changed | ordy | 0.337 s (0.335 to 0.342) | 0.348 s | 86 MiB |
| home-assistant, the first 2 of them | one import added | import-linter | 0.953 s (0.923 to 0.982) | 0.954 s | 131 MiB |
| home-assistant, the first 2 of them | one import added | ordy | 0.995 s (0.973 to 1.010) | 1.345 s | 258 MiB |
| home-assistant, 7 drawn, straight imports alone | first run | import-linter | 3.860 s (3.808 to 3.889) | 4.867 s | 151 MiB |
| home-assistant, 7 drawn, straight imports alone | first run | ordy | 1.668 s (1.634 to 1.709) | 3.736 s | 280 MiB |
| home-assistant, 7 drawn, straight imports alone | first run | tach | 0.902 s (0.892 to 0.907) | 2.809 s | 107 MiB |
| home-assistant, 7 drawn, straight imports alone | nothing changed | import-linter | 3.582 s (3.493 to 3.617) | 3.582 s | 131 MiB |
| home-assistant, 7 drawn, straight imports alone | nothing changed | ordy | 0.381 s (0.374 to 0.390) | 0.392 s | 86 MiB |
| home-assistant, 7 drawn, straight imports alone | nothing changed | tach | 0.900 s (0.896 to 0.912) | 2.803 s | 107 MiB |
| home-assistant, 7 drawn, straight imports alone | one import added | import-linter | 3.540 s (3.503 to 3.609) | 3.541 s | 131 MiB |
| home-assistant, 7 drawn, straight imports alone | one import added | ordy | 1.054 s (1.028 to 1.096) | 1.428 s | 257 MiB |
| home-assistant, 7 drawn, straight imports alone | one import added | tach | 0.901 s (0.893 to 0.914) | 2.808 s | 107 MiB |
| home-assistant, the graph | first run | grimp | 1.100 s (1.089 to 1.114) | 2.099 s | 143 MiB |
| home-assistant, the graph | first run | ordy in Python | 3.089 s (3.059 to 3.100) | 7.801 s | 462 MiB |
| home-assistant, the graph | nothing changed | grimp | 0.816 s (0.784 to 0.833) | 0.816 s | 123 MiB |
| home-assistant, the graph | nothing changed | ordy in Python | 0.526 s (0.516 to 0.538) | 0.542 s | 105 MiB |
| home-assistant, the graph | one import added | grimp | 0.805 s (0.781 to 0.828) | 0.805 s | 123 MiB |
| home-assistant, the graph | one import added | ordy in Python | 1.720 s (1.696 to 1.740) | 2.508 s | 419 MiB |
| home-assistant, the shortest chain between two modules | first run | grimp | 1.093 s (1.078 to 1.122) | 2.092 s | 143 MiB |
| home-assistant, the shortest chain between two modules | first run | ordy in Python | 3.075 s (3.051 to 3.187) | 7.754 s | 473 MiB |
| home-assistant, the shortest chain between two modules | first run | ordy | 2.809 s (2.777 to 2.833) | 7.505 s | 460 MiB |
| home-assistant, the shortest chain between two modules | nothing changed | grimp | 0.805 s (0.780 to 0.831) | 0.805 s | 123 MiB |
| home-assistant, the shortest chain between two modules | nothing changed | ordy in Python | 0.523 s (0.514 to 0.539) | 0.540 s | 105 MiB |
| home-assistant, the shortest chain between two modules | nothing changed | ordy | 0.248 s (0.245 to 0.258) | 0.266 s | 106 MiB |
| home-assistant, the shortest chain between two modules | one import added | grimp | 0.806 s (0.766 to 0.834) | 0.806 s | 123 MiB |
| home-assistant, the shortest chain between two modules | one import added | ordy in Python | 1.728 s (1.690 to 1.739) | 2.513 s | 419 MiB |
| home-assistant, the shortest chain between two modules | one import added | ordy | 1.412 s (1.392 to 1.452) | 2.203 s | 405 MiB |

### The AMD machine, whole

Linux-7.0.0-1020-azure-x86_64-with-glibc2.39, AMD EPYC 9V74 80-Core Processor, 4 processors

Python 3.12.3

import-linter: click==8.5.1, grimp==3.21, import-linter==2.18, markdown-it-py==4.4.0, mdurl==0.1.2, Pygments==2.21.0, rich==15.0.0

ordy: ordy==0.1.0, ordy-api==0.1.0

tach: gitdb==4.0.12, GitPython==3.2.1, markdown-it-py==4.4.0, mdurl==0.1.2, networkx==3.7, prompt_toolkit==3.0.53, pydot==4.0.1, Pygments==2.21.0, pyparsing==3.3.4, PyYAML==6.0.5, rich==15.0.0, smmap==5.0.3, tach==0.35.3, tomli_w==1.2.0, wcwidth==0.9.6

no peak below 16 MiB can be read: a program that does nothing shows it

| Case | State | Tool | Median of the wall time (range) | Processor | Peak |
|---|---|---|---|---|---|
| usethis, its own 12 contracts | first run | import-linter | 0.143 s (0.139 to 0.217) | 0.164 s | 31 MiB |
| usethis, its own 12 contracts | first run | ordy | 0.039 s (0.037 to 0.041) | 0.094 s | 22 MiB |
| usethis, its own 12 contracts | nothing changed | import-linter | 0.139 s (0.135 to 0.145) | 0.150 s | 30 MiB |
| usethis, its own 12 contracts | nothing changed | ordy | 0.012 s (0.012 to 0.013) | 0.016 s | 16 MiB |
| usethis, its own 12 contracts | one import added | import-linter | 0.139 s (0.136 to 0.142) | 0.150 s | 30 MiB |
| usethis, its own 12 contracts | one import added | ordy | 0.024 s (0.024 to 0.031) | 0.036 s | 19 MiB |
| wemake-python-styleguide, its own 6 | first run | import-linter | 0.137 s (0.134 to 0.177) | 0.149 s | 32 MiB |
| wemake-python-styleguide, its own 6 | first run | ordy | 0.024 s (0.023 to 0.026) | 0.047 s | 18 MiB |
| wemake-python-styleguide, its own 6 | nothing changed | import-linter | 0.135 s (0.128 to 0.228) | 0.136 s | 31 MiB |
| wemake-python-styleguide, its own 6 | nothing changed | ordy | 0.011 s (0.010 to 0.011) | 0.012 s | 16 MiB |
| wemake-python-styleguide, its own 6 | one import added | import-linter | 0.135 s (0.130 to 0.157) | 0.136 s | 31 MiB |
| wemake-python-styleguide, its own 6 | one import added | ordy | 0.019 s (0.018 to 0.021) | 0.025 s | 18 MiB |
| kedro, its own 4 | first run | import-linter | 0.131 s (0.128 to 0.150) | 0.144 s | 32 MiB |
| kedro, its own 4 | first run | ordy | 0.024 s (0.023 to 0.031) | 0.054 s | 19 MiB |
| kedro, its own 4 | nothing changed | import-linter | 0.126 s (0.123 to 0.246) | 0.127 s | 30 MiB |
| kedro, its own 4 | nothing changed | ordy | 0.010 s (0.010 to 0.011) | 0.011 s | 16 MiB |
| kedro, its own 4 | one import added | import-linter | 0.127 s (0.126 to 0.273) | 0.127 s | 30 MiB |
| kedro, its own 4 | one import added | ordy | 0.016 s (0.016 to 0.133) | 0.021 s | 17 MiB |
| opensre, its own 4 | first run | import-linter | 0.353 s (0.347 to 0.363) | 0.586 s | 53 MiB |
| opensre, its own 4 | first run | ordy | 0.444 s (0.439 to 0.475) | 1.152 s | 75 MiB |
| opensre, its own 4 | nothing changed | import-linter | 0.282 s (0.279 to 0.373) | 0.287 s | 48 MiB |
| opensre, its own 4 | nothing changed | ordy | 0.068 s (0.067 to 0.075) | 0.074 s | 25 MiB |
| opensre, its own 4 | one import added | import-linter | 0.282 s (0.279 to 0.295) | 0.287 s | 48 MiB |
| opensre, its own 4 | one import added | ordy | 0.234 s (0.227 to 0.294) | 0.335 s | 70 MiB |
| Django, 16 drawn | first run | import-linter | 1.468 s (1.446 to 1.478) | 1.567 s | 42 MiB |
| Django, 16 drawn | first run | ordy | 0.447 s (0.440 to 0.451) | 0.760 s | 76 MiB |
| Django, 16 drawn | nothing changed | import-linter | 1.442 s (1.421 to 1.515) | 1.443 s | 36 MiB |
| Django, 16 drawn | nothing changed | ordy | 0.317 s (0.309 to 0.341) | 0.386 s | 62 MiB |
| Django, 16 drawn | one import added | import-linter | 1.456 s (1.437 to 1.520) | 1.457 s | 36 MiB |
| Django, 16 drawn | one import added | ordy | 0.368 s (0.358 to 0.394) | 0.462 s | 71 MiB |
| home-assistant, 7 drawn | first run | import-linter | 17.802 s (17.194 to 18.438) | 18.924 s | 151 MiB |
| home-assistant, 7 drawn | first run | ordy | 8.596 s (8.517 to 8.720) | 10.846 s | 1490 MiB |
| home-assistant, 7 drawn | nothing changed | import-linter | 17.654 s (17.125 to 18.375) | 17.729 s | 131 MiB |
| home-assistant, 7 drawn | nothing changed | ordy | 7.239 s (7.121 to 7.327) | 7.242 s | 1354 MiB |
| home-assistant, 7 drawn | one import added | import-linter | 17.646 s (16.721 to 18.535) | 17.704 s | 131 MiB |
| home-assistant, 7 drawn | one import added | ordy | 7.950 s (7.874 to 8.087) | 8.317 s | 1463 MiB |
| home-assistant, the first 2 of them | first run | import-linter | 1.456 s (1.422 to 1.506) | 2.517 s | 151 MiB |
| home-assistant, the first 2 of them | first run | ordy | 1.863 s (1.841 to 1.904) | 4.105 s | 279 MiB |
| home-assistant, the first 2 of them | nothing changed | import-linter | 1.169 s (1.157 to 1.250) | 1.165 s | 131 MiB |
| home-assistant, the first 2 of them | nothing changed | ordy | 0.436 s (0.416 to 0.443) | 0.436 s | 86 MiB |
| home-assistant, the first 2 of them | one import added | import-linter | 1.167 s (1.156 to 1.198) | 1.168 s | 131 MiB |
| home-assistant, the first 2 of them | one import added | ordy | 1.283 s (1.191 to 1.351) | 1.635 s | 257 MiB |
| home-assistant, 7 drawn, straight imports alone | first run | import-linter | 4.024 s (3.989 to 4.087) | 5.093 s | 151 MiB |
| home-assistant, 7 drawn, straight imports alone | first run | ordy | 1.915 s (1.889 to 1.991) | 4.183 s | 279 MiB |
| home-assistant, 7 drawn, straight imports alone | first run | tach | 1.143 s (1.136 to 1.218) | 3.573 s | 111 MiB |
| home-assistant, 7 drawn, straight imports alone | nothing changed | import-linter | 3.729 s (3.662 to 3.781) | 3.731 s | 131 MiB |
| home-assistant, 7 drawn, straight imports alone | nothing changed | ordy | 0.474 s (0.454 to 0.540) | 0.484 s | 86 MiB |
| home-assistant, 7 drawn, straight imports alone | nothing changed | tach | 1.144 s (1.136 to 1.185) | 3.571 s | 110 MiB |
| home-assistant, 7 drawn, straight imports alone | one import added | import-linter | 3.740 s (3.675 to 3.842) | 3.741 s | 131 MiB |
| home-assistant, 7 drawn, straight imports alone | one import added | ordy | 1.322 s (1.291 to 1.390) | 1.692 s | 257 MiB |
| home-assistant, 7 drawn, straight imports alone | one import added | tach | 1.156 s (1.145 to 1.175) | 3.588 s | 114 MiB |
| home-assistant, the graph | first run | grimp | 1.264 s (1.236 to 1.275) | 2.326 s | 143 MiB |
| home-assistant, the graph | first run | ordy in Python | 3.573 s (3.490 to 3.705) | 8.660 s | 470 MiB |
| home-assistant, the graph | nothing changed | grimp | 0.993 s (0.959 to 1.028) | 0.991 s | 123 MiB |
| home-assistant, the graph | nothing changed | ordy in Python | 0.660 s (0.648 to 0.716) | 0.667 s | 105 MiB |
| home-assistant, the graph | one import added | grimp | 0.981 s (0.959 to 1.080) | 0.981 s | 123 MiB |
| home-assistant, the graph | one import added | ordy in Python | 2.206 s (2.143 to 2.277) | 2.946 s | 404 MiB |
| home-assistant, the shortest chain between two modules | first run | grimp | 1.266 s (1.252 to 1.289) | 2.332 s | 143 MiB |
| home-assistant, the shortest chain between two modules | first run | ordy in Python | 3.578 s (3.517 to 3.734) | 8.652 s | 462 MiB |
| home-assistant, the shortest chain between two modules | first run | ordy | 3.201 s (3.163 to 3.289) | 8.271 s | 462 MiB |
| home-assistant, the shortest chain between two modules | nothing changed | grimp | 0.987 s (0.963 to 1.080) | 0.986 s | 123 MiB |
| home-assistant, the shortest chain between two modules | nothing changed | ordy in Python | 0.692 s (0.652 to 0.742) | 0.671 s | 105 MiB |
| home-assistant, the shortest chain between two modules | nothing changed | ordy | 0.312 s (0.302 to 0.344) | 0.338 s | 106 MiB |
| home-assistant, the shortest chain between two modules | one import added | grimp | 0.977 s (0.947 to 1.045) | 0.977 s | 123 MiB |
| home-assistant, the shortest chain between two modules | one import added | ordy in Python | 2.246 s (2.158 to 2.324) | 2.961 s | 404 MiB |
| home-assistant, the shortest chain between two modules | one import added | ordy | 1.803 s (1.761 to 1.918) | 2.628 s | 406 MiB |

## 4. Run it yourself

On Linux or macOS, in a clone of this repository, with Python 3.12 or later, git, and the network:

```sh
python3 tools/compare/compare.py /tmp/compare
```

It makes one environment for each tool, from a lock that holds every package to its digest, and fetches each project at a fixed commit, all in the folder that you name. Then it checks itself: it plants a difference that it must report, and a stale cache that a first run must clear, and stops if either passes. Then it runs every case, and after each writes `results/table.md`, and each single run in `results/raw.tsv`. All eleven rounds took about half an hour on each of GitHub's machines; `--rounds 1` is a quick look.

[`cases.toml`](../tools/compare/cases.toml) holds the versions, the projects with their commits, and the cases. `draw()`, in [`compare.py`](../tools/compare/compare.py), writes the contracts that we drew into the project's folder, each case over the one before. So a run leaves Django's 16 there, and of home-assistant's only the last, the straight imports alone: `compare.ini`, and Tach's `tach.toml`.

## 5. Where each row comes from

The pages of the other tools are linked at the version that we tried.

1. **Kinds of rule.** import-linter has [six types](https://github.com/import-linter/import-linter/blob/v2.18/docs/contract_types/index.md), and `acyclic_siblings` is the one for cycles: "Forbid dependency cycles between siblings." "[If none of the built in contract types serve your needs, you can define a custom contract type.](https://github.com/import-linter/import-linter/blob/v2.18/docs/custom_contract_types.md)" `ordy check --compat` reads import-linter's contracts; of the six types it does not judge `private_modules`, nor a contract that gives `allowed_imports`, nor a type of your own, and it says which it left. grimp: `find_illegal_dependencies_for_layers`, "[Find dependencies that don't conform to the supplied layered architecture.](https://github.com/python-grimp/grimp/blob/v3.21/docs/usage.rst)"; and `nominate_cycle_breakers`, "[Choose an approximately minimal set of dependencies that, if removed, would make the supplied packages acyclic.](https://github.com/python-grimp/grimp/blob/v3.21/docs/usage.rst)" Tach: [modules, interfaces and layers](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/configuration.md); and `forbid_circular_dependencies`, "[a flag which causes `tach check` to fail if any circular dependencies are detected](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/configuration.md)". It judges what the modules declare: it refused two that name each other, and passed two that import each other and declare nothing. ordy: [Writing rules](writing-rules.md).
2. **Through other files.** ordy: "[A `[[forbid]]` follows every import, through any number of files.](writing-rules.md#1-one-part-never-loads-another)" import-linter: "[Indirect imports will also be checked.](https://github.com/import-linter/import-linter/blob/v2.18/docs/contract_types/forbidden.md)" grimp: [`find_shortest_chain`](https://github.com/python-grimp/grimp/blob/v3.21/docs/usage.rst). Tach: a tree where `prices` must not depend on `database`, and reaches it only through `orders`, passed `tach check`; with `database` imported straight, it failed.
3. **Breaches already there.** ordy: "[a breach that the base already holds is owed, and only a new one refuses](from-import-linter.md)". Some faults that are no breach refuse a change too, as a rule that is left naming nothing: [the check's page](spec/check.md) lists them. import-linter's [`ignored_imports`](https://github.com/import-linter/import-linter/blob/v2.18/docs/contract_types/index.md): "These imports will be ignored: if the import would cause a contract to be broken, adding it to the list will cause the contract to be kept instead." Tach: "[Any undeclared dependencies will be automatically resolved by adding the corresponding dependencies to your `tach.toml` file.](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/commands.md)" It can also mark one as deprecated, and then "[`tach check` will not error on deprecated dependencies, but it will surface each import that uses the deprecated dependency.](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/deprecate.md)" A comment, [`tach-ignore`](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/tach-ignore.md), lets one import pass, and a module can be [unchecked](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/unchecked-modules.md), "to better support incremental adoption of Tach".
4. **What others may import.** ordy: "[`publishes` what others may import of it](writing-rules.md#8-a-folder-that-says-what-it-imports-and-what-it-offers)". import-linter's `protected` type: "[Prevent modules from being directly imported, except by modules in an allow-list.](https://github.com/import-linter/import-linter/blob/v2.18/docs/contract_types/index.md)" Its `private_modules` type: "[Prevent modules whose names begin with an underscore from being imported from outside their parent package.](https://github.com/import-linter/import-linter/blob/v2.18/docs/contract_types/index.md)" Tach's interfaces "[define the imports that are allowed from that module](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/configuration.md)", and a module's `visibility` is "[a list of other modules which can import from this module](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/configuration.md)".
5. **The command line.** ordy: [`why`, `reach`, `dependents` and `query`](spec/questions.md). import-linter: `explore`, in the browser, and `drawgraph`, as DOT, show "[the dependencies between all the immediate children of the package you're viewing](https://github.com/import-linter/import-linter/blob/v2.18/docs/ui.md)". Each can label an arrow "[with the total number of individual import statements it represents](https://github.com/import-linter/import-linter/blob/v2.18/docs/ui.md)", and mark "[a minimal set of dependencies that, if removed, would make the graph acyclic](https://github.com/import-linter/import-linter/blob/v2.18/docs/ui.md)". Its other command, `lint`, gives a chain of imports in the report of a broken contract. grimp installs no command. Tach: [`tach map`](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/commands.md), whose `--closure` "can be used to find all transitive dependencies for a specific file path", and [`tach report`](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/commands.md), "showing the file and line number of each module dependency, module usage, and external dependency".
6. **Inside a Python process.** ordy: [the Python package](spec/python.md), whose `ordy.grimp` answers under grimp's own names. grimp: "[Grimp provides an API in the form of an `ImportGraph`](https://github.com/python-grimp/grimp/blob/v3.21/docs/usage.rst)", with `add_import` and `remove_import`. import-linter gives a contract type of your own "[a Grimp `ImportGraph` of your project, which can be used to inspect / analyse any dependencies](https://github.com/import-linter/import-linter/blob/v2.18/docs/custom_contract_types.md)"; outside one, [its Python API](https://github.com/import-linter/import-linter/blob/v2.18/docs/api.md) reads your configuration. Tach: no page describes one. Called from Python, three names of its module `tach.extension` answered: `get_project_imports`, a file's imports with their lines; `DependentMap`, the files that a file loads or that load it; and `check`, what `tach check` finds.
7. **A picture.** import-linter: "[Import Linter provides a local browser-based interface that you can use to explore the architecture of any installed Python package.](https://github.com/import-linter/import-linter/blob/v2.18/docs/ui.md)" grimp: [its page on NetworkX](https://github.com/python-grimp/grimp/blob/v3.21/docs/networkx.rst), "a third-party Python library with a large number of algorithms for working with graphs". Tach: "[Tach will generate a visual representation of your dependency graph!](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/commands.md)" We did not run `tach show --web`, which sends the graph to a site.
8. **Tests owed.** ordy: [`ordy impact`](spec/impact.md). Tach: "[running `tach test` will perform impact analysis](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/commands.md)".
9. **Declared packages.** Tach: "[Tach can validate that the external imports in your Python packages match your declared package dependencies](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/commands.md)". `ordy check` passed the same tree.
10. **Setting it up.** ordy: [`ordy init`](spec/init.md), and [a commit hook](coding-agents.md#2-a-commit-hook). import-linter: [its hook for pre-commit](https://github.com/import-linter/import-linter/blob/v2.18/docs/get_started/run.md). Tach: "[Tach provides a guided setup process in `tach init`.](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/commands.md)" [its extension](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/vscode.md), and "[Tach can be installed into your development workflow automatically as a pre-commit hook.](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/commands.md)"

The two differences below the table: a folder in no repository is [refused by ordy](spec/profile.md), and Tach's pages say that "[dynamic imports (e.g. using a string path) and dynamic names (e.g. using `setattr`, `locals`, `globals`) are not supported](https://github.com/tach-org/tach/blob/v0.35.3/docs/usage/faq.md)". Its setting `include_string_imports` stands in [its source](https://github.com/tach-org/tach/blob/v0.35.3/src/config/project.rs): with it, `tach check` refused a module named in a string as `shop.store.api`, and let one named as `shop.database` pass.
