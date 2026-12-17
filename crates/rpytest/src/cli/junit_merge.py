"""Merge native pytest reports without flattening traceback text or case properties."""
import datetime
import pathlib
import socket
import sys
import xml.etree.ElementTree as ET

directory, prefix, duration_ms, total = sys.argv[1:]
batches = sorted(pathlib.Path(directory).glob("batch-*.xml"))
if not batches and int(total):
    sys.exit("the daemon produced no JUnit batches; check that the CLI and daemon versions match")

root = ET.Element("testsuites", name="pytest tests")
suite = ET.SubElement(root, "testsuite", name="pytest")
counts = dict.fromkeys(("tests", "failures", "errors", "skipped"), 0)
cases = []
properties = []
timestamps = []
for batch in batches:
    fragment = ET.parse(batch).getroot().find("testsuite")
    if fragment is None:
        sys.exit(f"missing testsuite in {batch.name}")
    suite.set("name", fragment.get("name", "pytest"))
    for key in counts:
        counts[key] += int(fragment.attrib[key])
    timestamps.append(fragment.attrib["timestamp"])
    properties.extend(fragment.findall("./properties/property"))
    for case in fragment.findall("testcase"):
        if prefix:
            case.set("classname", prefix + "." + case.get("classname", ""))
        cases.append(case)

if int(total) and not counts["tests"]:
    sys.exit("pytest did not report any of the selected tests; check the daemon diagnostics")

suite.attrib.update({key: str(value) for key, value in counts.items()})
suite.set("hostname", socket.gethostname())
suite.set("time", f"{int(duration_ms) / 1000:.3f}")
suite.set("timestamp", min(timestamps) if timestamps else datetime.datetime.now().isoformat())
if properties:
    ET.SubElement(suite, "properties").extend(properties)
if len(batches) > 1:
    cases.sort(key=lambda case: (case.get("classname", ""), case.get("name", "")))
suite.extend(cases)
ET.ElementTree(root).write(sys.stdout.buffer, encoding="utf-8", xml_declaration=True)
