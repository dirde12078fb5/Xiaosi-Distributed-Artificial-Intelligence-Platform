# SPDX-License-Identifier: MIT
# Copyright (c) 2026 小思分布式人工智能平台
defmodule Nas.MixProject do
  use Mix.Project

  def project do
    [
      app: :nas,
      version: "1.0.0",
      elixir: "~> 1.15",
      start_permanent: Mix.env() == :prod,
      deps: deps()
    ]
  end

  def application do
    [
      extra_applications: [:logger, :crypto],
      mod: {Nas.Application, []}
    ]
  end

  defp deps do
    [
      {:plug_cowboy, "~> 2.6"},
      {:jason, "~> 1.4"},
      {:poison, "~> 5.0"}
    ]
  end
end