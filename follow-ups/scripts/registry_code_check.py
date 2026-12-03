"""Read-only check of the testnet genesis registry code and the embedded artifact.

Usage: registry_code_check.py <TN root>
Prints the keccak of the testnet genesis registry code and whether the expected EIP-712
name and version hashes appear in it and in the artifact's runtime code.
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from keccak import keccak256  # noqa: E402

root = sys.argv[1]
text = open(os.path.join(root, "chain-configs/testnet/genesis.yaml")).read()
m = re.search(r'"0x07e17e17e17e17e17e17e17e17e17e17e17e17e1":\s*\n\s*balance: "[^"]*"\s*\n\s*code: "0x([0-9a-fA-F]+)"', text)
pre = bytes.fromhex(m.group(1))
art = json.load(open(os.path.join(root, "tn-contracts/artifacts/ConsensusRegistry.json")))
obj = art["deployedBytecode"]["object"]
post = bytes.fromhex(obj[2:] if obj.startswith("0x") else obj)

name_hash = keccak256(b"Telcoin StakeManager")
version_hash = keccak256(b"1")
print("testnet genesis registry code length", len(pre))
print("testnet genesis registry code keccak 0x" + keccak256(pre).hex())
print("artifact runtime code keccak        0x" + keccak256(post).hex())
print("name hash 0x" + name_hash.hex())
for label, code in (("testnet genesis", pre), ("artifact", post)):
    print(label, "contains name hash:", name_hash in code, "| contains version hash:", version_hash in code)
