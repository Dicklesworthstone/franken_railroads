// Resolve historical test inputs through the publisher's single digest
// inventory. A browser opening the public index takes the current route.
const {execFileSync}=require("node:child_process")
const {resolve}=require("node:path")

module.exports=function legacyPage(folder){
  const code=`
from pathlib import Path
import sys
from publish import LEGACY, launcher, regular, source_path
folder = Path(sys.argv[1])
index = folder/"index.html"
if folder.name in LEGACY and regular(index) == launcher("../current/index.html"):
    index = source_path(index, LEGACY[folder.name])
print(index)
`
  return execFileSync("python3",["-B","-c",code,resolve(folder)],{cwd:__dirname,encoding:"utf8"}).trimEnd()
}
