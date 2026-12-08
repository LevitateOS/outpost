.PHONY: qemu-check qemu-test

qemu-check:
	./tools/qemu/qemu-test.sh check

qemu-test:
	./tools/qemu/qemu-test.sh test
