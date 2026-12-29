# beonux-i18n · benchmarks

`make bench` runs each public step nine times on 4000 texts, about as many as the shell of Beonux has, and prints the middle one.

| Step | Time |
| :--- | ---: |
| Read `English = French` | 0.35 ms |
| Read JSON | 0.72 ms |
| Read the word list | 0.004 ms |
| Check | 3.31 ms |
| Apply an exception | 0.23 ms |
| Name a city | 0.002 ms |
| Command `check` | 7.86 ms |
| Command `compare` | 2.20 ms |

Measured on a Ryzen AI 9 HX 370 with Linux 7.4 on 29 December 2026, while other work ran on the computer. In the file for the commands, every text has something to repair, which is the slowest case.
