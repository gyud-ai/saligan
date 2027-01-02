// Package interop compares what Saligan makes with what other projects' tools make.
package interop

import (
	"bufio"
	"crypto/sha256"
	"encoding/binary"
	"fmt"
	"os"
	"strings"
	"testing"

	"golang.org/x/mod/sumdb/tlog"
)

const entries = 100

// TestTree makes the same tree as examples/tree_for_comparison.rs with Go's own library, and expects
// every root hash and proof to be the same. SALIGAN_TREE is the file with that program's output.
func TestTree(t *testing.T) {
	path := os.Getenv("SALIGAN_TREE")
	if path == "" {
		t.Fatal("set SALIGAN_TREE to the output of the example tree_for_comparison")
	}
	file, err := os.Open(path)
	if err != nil {
		t.Fatal(err)
	}
	defer file.Close()

	lines := bufio.NewScanner(file)
	compare := func(want string) {
		t.Helper()
		if !lines.Scan() {
			t.Fatalf("the file ends before %q", want)
		}
		if got := lines.Text(); got != want {
			t.Fatalf("Saligan and Go disagree:\nSaligan: %s\nGo:      %s", got, want)
		}
	}

	var stored []tlog.Hash
	reader := tlog.HashReaderFunc(func(indexes []int64) ([]tlog.Hash, error) {
		hashes := make([]tlog.Hash, len(indexes))
		for i, index := range indexes {
			hashes[i] = stored[index]
		}
		return hashes, nil
	})
	compare(fmt.Sprintf("root 0 %x", sha256.Sum256(nil)))
	for size := int64(1); size <= entries; size++ {
		// Entry n is leaf n-1.
		fingerprint := sha256.Sum256(binary.BigEndian.AppendUint64(nil, uint64(size)))
		hashes, err := tlog.StoredHashes(size-1, fingerprint[:], reader)
		if err != nil {
			t.Fatal(err)
		}
		stored = append(stored, hashes...)

		root, err := tlog.TreeHash(size, reader)
		if err != nil {
			t.Fatal(err)
		}
		compare(fmt.Sprintf("root %d %x", size, root[:]))
		for number := int64(1); number <= size; number++ {
			inclusion, err := tlog.ProveRecord(size, number-1, reader)
			if err != nil {
				t.Fatal(err)
			}
			compare(fmt.Sprintf("inclusion %d %d %s", number, size, list(inclusion)))
			growth, err := tlog.ProveTree(size, number, reader)
			if err != nil {
				t.Fatal(err)
			}
			compare(fmt.Sprintf("growth %d %d %s", number, size, list(growth)))
		}
	}
	if lines.Scan() {
		t.Fatalf("the file goes on after the last size: %q", lines.Text())
	}
	if err := lines.Err(); err != nil {
		t.Fatal(err)
	}
}

func list(hashes []tlog.Hash) string {
	texts := make([]string, len(hashes))
	for i, hash := range hashes {
		texts[i] = fmt.Sprintf("%x", hash[:])
	}
	return strings.Join(texts, ",")
}
