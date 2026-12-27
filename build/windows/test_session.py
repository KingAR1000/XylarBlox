"""Play through the packaged launcher with a stand-in for Roblox and check what reaches it."""
import ctypes
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ABOVE_NORMAL_PRIORITY = 0x8000
QUERY_LIMITED_INFORMATION = 0x1000
LINK = "roblox://placeId=1818&gameInstanceId=fake-job"

launcher, stand_in = map(Path, sys.argv[1:])
kernel = ctypes.windll.kernel32
kernel.OpenProcess.restype = ctypes.c_void_p
kernel.GetPriorityClass.argtypes = [ctypes.c_void_p]


def wait_for(description, check, patience=45):
    deadline = time.monotonic() + patience
    while time.monotonic() < deadline:
        found = check()
        if found:
            print("ok:", description)
            return found
        time.sleep(0.5)
    sys.exit(f"FAILED: {description}")


def roblox_process():
    listed = subprocess.check_output(
        ["tasklist", "/FI", "IMAGENAME eq RobloxPlayerBeta.exe", "/FO", "CSV", "/NH"], text=True
    )
    fields = listed.split('","')
    return int(fields[1]) if len(fields) > 1 else None


def priority_of(process):
    handle = kernel.OpenProcess(QUERY_LIMITED_INFORMATION, False, process)
    return kernel.GetPriorityClass(handle)


def contents_of(file):
    return file.read_text(encoding="utf-8") if file.is_file() else ""


with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
    root = Path(folder)
    version = root / "Roblox" / "Versions" / "version-fake"
    sounds = version / "content" / "sounds"
    sounds.mkdir(parents=True)
    (sounds / "test.ogg").write_text("original")
    (version / "RobloxPlayerBeta.exe").write_bytes(stand_in.read_bytes())
    mods = root / "xylarblox" / "modifications" / "sounds"
    mods.mkdir(parents=True)
    (mods / "test.ogg").write_text("mod")
    (root / "xylarblox" / "config.toml").write_text(
        'process_priority = "above_normal"\n'
        "ultra_performance = true\n"
        "compress_roblox = true\n"
        "[fast_flags]\n"
        "DFIntExample = 7\n"
    )
    environment = dict(
        os.environ,
        LOCALAPPDATA=folder,
        XDG_CONFIG_HOME=folder,
        XDG_DATA_HOME=folder,
        XDG_CACHE_HOME=str(root / "cache"),
        GSK_RENDERER="cairo",
    )
    session = subprocess.Popen(
        [launcher, "--roblox", LINK], env=environment, stderr=open(root / "errors.txt", "w")
    )
    try:
        process = wait_for("Roblox starts", roblox_process)
        wait_for(
            "the link reaches Roblox",
            lambda: contents_of(root / "Roblox" / "arguments.txt") == LINK,
        )
        flags = json.loads(contents_of(version / "ClientSettings" / "ClientAppSettings.json"))
        assert str(flags["DFIntExample"]) == "7", flags
        assert len(flags) > 3, flags
        print("ok: FastFlags and the preset are written")
        print("mod in place:", contents_of(sounds / "test.ogg"))
        assert contents_of(sounds / "test.ogg") == "mod"
        wait_for("the priority is raised", lambda: priority_of(process) == ABOVE_NORMAL_PRIORITY)
        wait_for(
            "the joined server is remembered",
            lambda: "fake-job" in contents_of(root / "xylarblox" / "server-history.json"),
        )
        assert session.poll() is None, "XylarBlox closed while Roblox was open"
        subprocess.run(["taskkill", "/IM", "RobloxPlayerBeta.exe"], check=True)
        wait_for("XylarBlox ends with the game", lambda: session.poll() is not None)
        assert session.returncode == 0, session.returncode
    finally:
        session.kill()
        subprocess.run(["taskkill", "/F", "/IM", "RobloxPlayerBeta.exe"], capture_output=True)
        print(contents_of(root / "errors.txt"))
