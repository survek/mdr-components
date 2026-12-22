// Try the library before pushing it: this folder is a docs project that uses
// the library like anyone else would, but from the folder above instead of
// GitHub. Edit a component, run `mdr view index.mdr`, see the change. No tag,
// no push, no checksum server.
//
// Because this folder has its own mdr.mod, it is not part of the library's
// code (or its hash).
module example

mdr 0.1

require github.com/survek/mdr-components v0.0.0

replace github.com/survek/mdr-components => ../
