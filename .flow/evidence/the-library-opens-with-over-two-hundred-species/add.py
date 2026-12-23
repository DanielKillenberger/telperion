"""Adds the species of added.json: another species' first rows plus its own rows in changes.json.
  python3 -I add.py <hydrated families dir>"""
import json, sys

folder = sys.argv[1]
for index, entry in json.load(open("added.json")).items():
    family = json.load(open(f"{folder}/s_{entry['from']:03d}.json"))
    family["age"], family["skeleton"]["seed"] = entry["age"], entry["seed"]
    json.dump(family, open(f"{folder}/s_{int(index):03d}.json", "w"))
