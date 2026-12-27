// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
package com.xiaosi.nas.repository;

import com.xiaosi.nas.entity.User;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.stereotype.Repository;
import java.util.Optional;

@Repository
public interface UserRepository extends JpaRepository<User, Long> {
    Optional<User> findByUsername(String username);
    boolean existsByUsername(String username);
}