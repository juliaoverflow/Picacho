#!/usr/bin/env python3
"""Checks the command line's JSON Schemas (`manage/automation/schema.rs`)
with the `jsonschema` package, apart from the tests' own validator:

- every schema `picacho schema` prints is valid draft 2020-12;
- every value the tests check passes or fails here as it does there.

Usage: scripts/check-json-schemas.py [SAMPLES.json]

Without SAMPLES.json, runs the ignored test that writes them first. Needs
`jsonschema` (pip install jsonschema, in a virtual environment).
"""
import json
import os
import subprocess
import sys
import tempfile

try:
    from jsonschema import Draft202012Validator, ValidationError, validators
except ImportError:
    sys.exit("check-json-schemas: needs the jsonschema package (pip install jsonschema)")


def max_bytes(validator, limit, instance, schema):
    """`x-picacho-max-bytes`: a string's limit in UTF-8 bytes, which
    `maxLength` (characters) can't say."""
    if isinstance(instance, str) and len(instance.encode("utf-8")) > limit:
        yield ValidationError(f"longer than {limit} bytes")


# Draft 2020-12, with Picacho's one keyword of its own.
Validator = validators.extend(Draft202012Validator, {"x-picacho-max-bytes": max_bytes})


def samples_path(argv):
    if len(argv) > 1:
        return argv[1]
    path = os.path.join(tempfile.mkdtemp(prefix="picacho-schemas-"), "samples.json")
    env = dict(os.environ, PICACHO_SCHEMA_SAMPLES=path)
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    subprocess.run(
        [
            "cargo", "test", "--locked", "--bin", "picacho",
            "schemas_agree_with_another_validator", "--", "--ignored", "--exact",
            "manage::automation::schema::tests::schemas_agree_with_another_validator",
        ],
        cwd=root,
        env=env,
        check=True,
    )
    return path


def standalone_schemas(value, at="$"):
    """Each object carrying `$schema`: a document of its own."""
    if isinstance(value, dict):
        if "$schema" in value:
            yield at, value
        for key, inner in value.items():
            yield from standalone_schemas(inner, f"{at}.{key}")
    elif isinstance(value, list):
        for i, inner in enumerate(value):
            yield from standalone_schemas(inner, f"{at}[{i}]")


def main(argv):
    with open(samples_path(argv), encoding="utf-8") as f:
        samples = json.load(f)
    failures = []
    documents = list(standalone_schemas(samples["document"]))
    for at, schema in documents:
        if schema["$schema"] != samples["dialect"]:
            failures.append(f"{at}: dialect {schema['$schema']}")
        try:
            Draft202012Validator.check_schema(schema)
        except Exception as e:  # noqa: BLE001 - said, then counted
            failures.append(f"{at}: not a valid schema: {e}")
    for i, case in enumerate(samples["checked"]):
        try:
            Draft202012Validator.check_schema(case["schema"])
        except Exception as e:  # noqa: BLE001
            failures.append(f"case {i}: not a valid schema: {e}")
            continue
        errors = list(Validator(case["schema"]).iter_errors(case["value"]))
        if case["valid"] and errors:
            failures.append(f"case {i}: should pass: {errors[0].message}")
        elif not case["valid"] and not errors:
            failures.append(f"case {i}: should fail: {json.dumps(case['value'])[:200]}")
    for failure in failures:
        print(failure, file=sys.stderr)
    print(
        f"{len(documents)} schemas, {len(samples['checked'])} cases, "
        f"{len(failures)} disagreements"
    )
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
