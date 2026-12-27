// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
package com.xiaosi.nas.repository;

import com.xiaosi.nas.entity.FileInfo;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.stereotype.Repository;
import java.util.List;
import java.util.Optional;

@Repository
public interface FileInfoRepository extends JpaRepository<FileInfo, Long> {
    Optional<FileInfo> findByPath(String path);
    List<FileInfo> findByOwnerId(Long ownerId);
    List<FileInfo> findByVolumeId(Long volumeId);
    List<FileInfo> findByIsDirectoryTrue();
}