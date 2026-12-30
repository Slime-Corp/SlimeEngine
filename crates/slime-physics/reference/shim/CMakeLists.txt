# Builds Jolt, and the thin C layer over it, into two static libraries.
cmake_minimum_required(VERSION 3.20)
project(slime_physics_reference CXX)
# The layer is a target of the same project, so that it takes Jolt's definitions and instructions from Jolt itself: a mismatch would
# change the layout of its types.
add_subdirectory(${JOLT_SOURCE}/Build ${CMAKE_BINARY_DIR}/jolt)
add_library(jolt_shim STATIC jolt.cpp)
target_link_libraries(jolt_shim PUBLIC Jolt)
# As Jolt, which sets its own optimisation: the build type gives this layer none.
target_compile_options(jolt_shim PRIVATE -O3 -fno-rtti -fno-exceptions)
