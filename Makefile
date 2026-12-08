.PHONY: architecture-check qemu-check qemu-test qemu-verify runtime-check

architecture-check:
	./tests/check-architecture.sh

runtime-check:
	./tests/check-runtime.sh

qemu-check:
	./tools/qemu/qemu-test.sh check

qemu-test:
	./tools/qemu/qemu-test.sh test

qemu-verify:
	./tools/qemu/qemu-test.sh verify
