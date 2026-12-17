#!/bin/bash
# I can't be bothered to deal with this in the script so...
cd `dirname $0`
cd ..

check_success() {
	local success=$1
	if [ $success -ne 0 ]; then
		exit $success
	fi
}


cargo nextest run --features=test test_data_param_get -- --ignored
if [ ! -f tests/common/endpoints.json ]; then
	echo "Test failed, no data file"
	exit 1
fi
cargo nextest run --features=test test_param_ -- --ignored
check_success $?

cargo nextest run --features=test test_data_param_all -- --ignored
check_success $?

exit 0
