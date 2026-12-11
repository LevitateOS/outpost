.PHONY: architecture-check editor-check qemu-check qemu-redeploy qemu-test qemu-verify runtime-check

architecture-check:
	./tests/check-architecture.sh

runtime-check:
	./tests/check-runtime.sh

editor-check:
	./tests/check-editor.sh

qemu-check:
	./tools/qemu/qemu-test.sh check

qemu-test:
	./tools/qemu/qemu-test.sh test

qemu-redeploy:
	./tools/qemu/qemu-test.sh redeploy

qemu-verify:
	./tools/qemu/qemu-test.sh verify
