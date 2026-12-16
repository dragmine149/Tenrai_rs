#!/bin/bash
# I can't be bothered to deal with this in the script so...
cd `dirname $0`
cd ..

cargo nextest run --features=test test_data_param_get -- --ignored
if [ ! -f tests/common/endpoints.json ]; then
	echo "Test failed, no data file"
	exit 1
fi
cargo nextest run --features=test test_param_ -- --ignored

# Technically not needed check but eh.
if [ $? -eq 0 ]; then
	cargo nextest run --features=test test_data_param_all -- --ignored
fi
