package com.gaev.modulararch.user.impl;

import com.gaev.modulararch.user.contract.CreateUserRequest;
import com.gaev.modulararch.user.contract.User;
import com.gaev.modulararch.user.contract.UserService;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.net.URI;
import java.util.List;
import java.util.UUID;

/**
 * Package-private, like the service. Declared as a bean by {@link UserFeatureConfiguration}
 * rather than found by component scan, so the host stays the single wiring point.
 */
@RestController
@RequestMapping("/users")
final class UserController {

    private final UserService users;

    UserController(UserService users) {
        this.users = users;
    }

    @GetMapping
    List<User> list() {
        return users.listUsers();
    }

    @GetMapping("/{id}")
    ResponseEntity<User> get(@PathVariable UUID id) {
        return users.getUser(id)
                .map(ResponseEntity::ok)
                .orElseGet(() -> ResponseEntity.notFound().build());
    }

    @PostMapping
    ResponseEntity<User> create(@RequestBody CreateUserRequest request) {
        User user = users.createUser(request);
        return ResponseEntity.created(URI.create("/users/" + user.id())).body(user);
    }
}
