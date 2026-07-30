package com.gaev.modulararch.user.impl;

import com.gaev.modulararch.user.contract.CreateUserRequest;
import com.gaev.modulararch.user.contract.User;
import com.gaev.modulararch.user.contract.UserService;

import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Package-private on purpose: outside this package the only visible type is {@link UserService}.
 * Registered as a bean by {@link UserFeatureConfiguration}.
 */
final class InMemoryUserService implements UserService {

    private final Map<UUID, User> store = new ConcurrentHashMap<>();

    @Override
    public Optional<User> getUser(UUID id) {
        return Optional.ofNullable(store.get(id));
    }

    @Override
    public List<User> listUsers() {
        return List.copyOf(store.values());
    }

    @Override
    public User createUser(CreateUserRequest request) {
        User user = new User(UUID.randomUUID(), request.name(), request.email());
        store.put(user.id(), user);
        return user;
    }
}
