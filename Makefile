.PHONY: architecture-check qemu-check qemu-test

architecture-check:
	./tests/check-architecture.sh

qemu-check:
	./tools/qemu/qemu-test.sh check

qemu-test:
	./tools/qemu/qemu-test.sh test
