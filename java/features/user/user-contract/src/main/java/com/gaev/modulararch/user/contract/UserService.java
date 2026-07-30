package com.gaev.modulararch.user.contract;

import java.util.List;
import java.util.Optional;
import java.util.UUID;

/**
 * What the User feature offers to the rest of the application.
 *
 * <p>No {@code I} prefix — in Java the interface carries the plain name and the implementation
 * describes its strategy ({@code InMemoryUserService}).
 */
public interface UserService {

    Optional<User> getUser(UUID id);

    List<User> listUsers();

    User createUser(CreateUserRequest request);
}
