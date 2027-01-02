package interop

import (
	"bytes"
	"crypto/mldsa"
	"crypto/rand"
	"os"
	"path/filepath"
	"testing"

	"filippo.io/torchwood"
	"golang.org/x/mod/sumdb/note"
	"golang.org/x/mod/sumdb/tlog"
)

// The same tree as in examples/checkpoint_for_comparison.rs.
func head(t *testing.T) tlog.Tree {
	t.Helper()
	var stored []tlog.Hash
	reader := tlog.HashReaderFunc(func(indexes []int64) ([]tlog.Hash, error) {
		hashes := make([]tlog.Hash, len(indexes))
		for i, index := range indexes {
			hashes[i] = stored[index]
		}
		return hashes, nil
	})
	const size = 5
	for n := int64(1); n <= size; n++ {
		hashes, err := tlog.StoredHashes(n-1, bytes.Repeat([]byte{byte(n)}, 32), reader)
		if err != nil {
			t.Fatal(err)
		}
		stored = append(stored, hashes...)
	}
	root, err := tlog.TreeHash(size, reader)
	if err != nil {
		t.Fatal(err)
	}
	return tlog.Tree{N: size, Hash: root}
}

// folder is where the example checkpoint_for_comparison writes and reads its files.
func folder(t *testing.T) string {
	t.Helper()
	path := os.Getenv("SALIGAN_CHECKPOINTS")
	if path == "" {
		t.Fatal("set SALIGAN_CHECKPOINTS to the folder that checkpoint_for_comparison wrote to")
	}
	return path
}

// TestTorchwoodReadsSaligan checks Saligan's checkpoint with each of its keys alone, and with both.
func TestTorchwoodReadsSaligan(t *testing.T) {
	read := func(name string) string {
		data, err := os.ReadFile(filepath.Join(folder(t), name))
		if err != nil {
			t.Fatal(err)
		}
		return string(data)
	}
	signed := []byte(read("saligan-checkpoint.txt"))
	var both []note.Verifier
	for _, name := range []string{"saligan-ed25519.txt", "saligan-ml-dsa-44.txt"} {
		verifier, err := torchwood.NewLogVerifier(read(name))
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		both = append(both, verifier)
	}
	for _, verifiers := range [][]note.Verifier{both[:1], both[1:], both} {
		opened, err := note.Open(signed, note.VerifierList(verifiers...))
		if err != nil {
			t.Fatal(err)
		}
		if len(opened.Sigs) != len(verifiers) || len(opened.Sigs)+len(opened.UnverifiedSigs) != 2 {
			t.Fatalf("%d signatures passed, and %d were ignored", len(opened.Sigs), len(opened.UnverifiedSigs))
		}
		checkpoint, err := torchwood.ParseCheckpoint(opened.Text)
		if err != nil {
			t.Fatal(err)
		}
		if checkpoint.Origin != "example.org/from-saligan" || checkpoint.Tree != head(t) || checkpoint.Extension != "" {
			t.Fatalf("unexpected checkpoint: %v", checkpoint)
		}
	}
}

// TestTorchwoodSignsForSaligan saves a checkpoint that the Rust example reads afterwards.
func TestTorchwoodSignsForSaligan(t *testing.T) {
	const origin = "example.org/from-torchwood"
	secret, ed25519, err := note.GenerateKey(rand.Reader, origin)
	if err != nil {
		t.Fatal(err)
	}
	first, err := note.NewSigner(secret)
	if err != nil {
		t.Fatal(err)
	}
	key, err := mldsa.GenerateKey(mldsa.MLDSA44())
	if err != nil {
		t.Fatal(err)
	}
	second, err := torchwood.NewCosignatureSigner(origin, key)
	if err != nil {
		t.Fatal(err)
	}
	text := torchwood.Checkpoint{Origin: origin, Tree: head(t)}.String()
	signed, err := note.Sign(&note.Note{Text: text}, first, second)
	if err != nil {
		t.Fatal(err)
	}
	for name, data := range map[string]string{
		"torchwood-checkpoint.txt": string(signed),
		"torchwood-ed25519.txt":    ed25519,
		"torchwood-ml-dsa-44.txt":  second.Verifier().String(),
	} {
		if err := os.WriteFile(filepath.Join(folder(t), name), []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
	}
}
