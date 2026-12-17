"""Compare one real isolated rpytest run with pytest's own JUnit report."""
import collections
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time
import xml.etree.ElementTree as ET


def outcomes(path):
    suite = ET.parse(path).getroot().find("testsuite")
    counts = tuple(int(suite.attrib[key]) for key in ("tests", "failures", "errors", "skipped"))
    cases = collections.Counter(
        (case.attrib["classname"], case.attrib["name"],
         next((child.tag for child in case if child.tag in ("failure", "error", "skipped")), "passed"))
        for case in suite.findall("testcase")
    )
    return counts, cases


cli, daemon, example = map(pathlib.Path, sys.argv[1:])
with tempfile.TemporaryDirectory() as tmp:
    project = pathlib.Path(tmp)
    tests = project / "tests"
    tests.mkdir()
    (project / "pytest.ini").write_text("[pytest]\njunit_suite_name = sandbox\n", encoding="utf-8")
    shutil.copyfile(example, tests / "test_example.py")
    (tests / "test_mixed.py").write_text("""
import pytest

@pytest.fixture
def broken():
    raise ValueError("setup <failed>")

class TestResult:
    @pytest.mark.parametrize("value", ["a&b", "bracket[id]"], ids=["amp", "bracket[id]"])
    def test_failure(self, value):
        assert value == "pass"

    def test_error(self, broken):
        pass
""", encoding="utf-8")
    env = {**os.environ, "XDG_RUNTIME_DIR": tmp, "PYTHON_PATH": sys.executable}
    socket = project / "rpytest.sock"
    with subprocess.Popen([daemon, "--socket", socket, "--storage", project / "db"],
                          cwd=project, env=env, stdout=subprocess.DEVNULL) as server:
        try:
            for _ in range(100):
                if socket.exists() or server.poll() is not None:
                    break
                time.sleep(0.05)
            assert socket.exists(), "daemon failed to start"
            for command, report in (([sys.executable, "-m", "pytest"], "pytest.xml"),
                                    ([cli, "-n", "2"], "artifacts/rpytest.xml")):
                run = subprocess.run([*command, "--junit-prefix", "ci", "--junitxml", report, "tests"],
                                     cwd=project, env=env, timeout=60)
                assert run.returncode == 1
            actual = project / "artifacts/rpytest.xml"
            assert outcomes(actual) == outcomes(project / "pytest.xml"), (outcomes(actual), outcomes(project / "pytest.xml"))
            suite = ET.parse(actual).getroot().find("testsuite")
            assert suite.attrib["name"] == "sandbox"
            assert all(case.attrib["classname"].startswith("ci.") for case in suite.findall("testcase"))
            assert all("line" in case.attrib and "file" in case.attrib for case in suite.findall("testcase"))
            assert "setup <failed>" in suite.find(".//error").text
            assert "Demonstrating skip" in suite.find(".//skipped").attrib["message"]
            empty = subprocess.run([cli, "-k", "no_such_test", "--junitxml", actual],
                                   cwd=project, env=env, timeout=60)
            assert empty.returncode == 5
            assert outcomes(actual) == ((0, 0, 0, 0), collections.Counter())
        finally:
            server.terminate()
