package com.gaev.modulararch.user.contract;

import java.util.UUID;

public record User(UUID id, String name, String email) {
}
