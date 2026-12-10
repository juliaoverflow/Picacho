#!/usr/bin/env python3
"""Two DAV clients other apps are built on, against Picacho's CalDAV/CardDAV
server for apps on this device: python-caldav (calendars, tasks, notes) and
vdirsyncer (khal's and many others' sync, both CalDAV and CardDAV).

Run by the ignored test `real_dav_clients_sync_with_it`
(src/manage/proton_pim_tests.rs), which starts a server, sets
DAV_URL, DAV_USER and DAV_PASSWORD, runs the command in
PICACHO_DAV_CLIENTS, and then checks what Picacho has:

    python3 -m venv /tmp/davclients/venv
    /tmp/davclients/venv/bin/pip install caldav vdirsyncer
    PICACHO_DAV_CLIENTS="/tmp/davclients/venv/bin/python -I scripts/dav/real-clients.py" \\
        cargo test --locked real_dav_clients -- --ignored

What it does, in order, each step checked:
1. python-caldav finds the principal and its calendars, adds a task to the
   task list, marks it done, adds a note to the notebook and lists both.
2. vdirsyncer syncs the task list and the address book into folders, adds
   a card there and syncs again, so Picacho has it.
"""
import os
import pathlib
import subprocess
import sys
import tempfile

import caldav

URL = os.environ["DAV_URL"]
USER = os.environ["DAV_USER"]
PASSWORD = os.environ["DAV_PASSWORD"]
VDIRSYNCER = str(pathlib.Path(sys.executable).with_name("vdirsyncer"))


def check(ok, what):
    if not ok:
        sys.exit(f"real-clients: {what}")
    print(f"ok: {what}")


def python_caldav():
    client = caldav.DAVClient(url=URL, username=USER, password=PASSWORD)
    principal = client.principal()
    calendars = principal.calendars()
    names = [c.get_display_name() for c in calendars]
    check(any(n.startswith("Tasks") for n in names), f"the task list is found ({names})")
    check(any(n.startswith("Notes") for n in names), f"the notebook is found ({names})")
    tasks = next(c for c in calendars if c.get_display_name().startswith("Tasks"))
    notes = next(c for c in calendars if c.get_display_name().startswith("Notes"))

    tasks.save_todo(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//python-caldav//EN\r\n"
        "BEGIN:VTODO\r\nUID:py-1\r\nSUMMARY:From python-caldav\r\n"
        "X-PYTHON:kept\r\nEND:VTODO\r\nEND:VCALENDAR\r\n"
    )
    todo = tasks.todo_by_uid("py-1")
    check("From python-caldav" in todo.data, "the task reads back")
    todo.complete()
    check("COMPLETED" in tasks.todo_by_uid("py-1").data, "the task is done")

    notes.save_journal(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//python-caldav//EN\r\n"
        "BEGIN:VJOURNAL\r\nUID:py-note-1\r\nSUMMARY:From python-caldav\r\n"
        "DESCRIPTION:A note\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n"
    )
    check(
        any("py-note-1" in j.data for j in notes.journals()),
        "the note is listed",
    )


def vdirsyncer(root):
    status = root / "status"
    (root / "tasks").mkdir()
    (root / "contacts").mkdir()
    config = root / "config"
    config.write_text(
        f"""[general]
status_path = "{status}"

[pair tasks]
a = "tasks_local"
b = "tasks_remote"
collections = ["from b"]
conflict_resolution = "b wins"

[storage tasks_local]
type = "filesystem"
path = "{root / 'tasks'}"
fileext = ".ics"

[storage tasks_remote]
type = "caldav"
url = "{URL}"
username = "{USER}"
password = "{PASSWORD}"
item_types = ["VTODO"]

[pair contacts]
a = "contacts_local"
b = "contacts_remote"
collections = ["from b"]
conflict_resolution = "b wins"

[storage contacts_local]
type = "filesystem"
path = "{root / 'contacts'}"
fileext = ".vcf"

[storage contacts_remote]
type = "carddav"
url = "{URL}"
username = "{USER}"
password = "{PASSWORD}"
"""
    )

    def run(*args):
        done = subprocess.run(
            [VDIRSYNCER, "-c", str(config), *args],
            input="y\n" * 20,
            capture_output=True,
            text=True,
        )
        print(done.stdout + done.stderr)
        check(done.returncode == 0, f"vdirsyncer {' '.join(args)}")

    run("discover")
    run("sync")
    task_files = list((root / "tasks").rglob("*.ics"))
    check(
        any("From python-caldav" in f.read_text() for f in task_files),
        "vdirsyncer reads the task python-caldav wrote",
    )
    books = [d for d in (root / "contacts").iterdir() if d.is_dir()]
    check(len(books) >= 1, "vdirsyncer finds the address book")
    (books[0] / "vdir-1.vcf").write_text(
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:vdir-1\r\nFN:Vera Dirsyncer\r\n"
        "EMAIL:vera@example.org\r\nEND:VCARD\r\n"
    )
    run("sync")
    run("sync")


python_caldav()
with tempfile.TemporaryDirectory() as root:
    vdirsyncer(pathlib.Path(root))
print("real-clients: all done")
